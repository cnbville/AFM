//! The tape shows what the engine reads (developer's loop lane DL11): on
//! test-league games at each level, every job's cue list (`tape::cues_of`)
//! beside the ratings the match engine read for that man on that snap and
//! those that changed the play when they moved (`game::reads`,
//! `film::cue_check`). A rating that decides a job's snaps and isn't on its
//! list, or one on its list the engine never read for him, fails here.

use crate::attributes::Attr;
use crate::player::Level;
use crate::positions::Position;
use crate::world::scouting::film::cue_check;
use crate::world::scouting::film::tape::Role;

fn check(level: Level, games: usize) -> Vec<cue_check::Row> {
    let rows = cue_check::table(level, games, 11, false, true);
    let misses = cue_check::misses(&rows);
    let list: Vec<String> = misses.iter().map(|m| m.to_string()).collect();
    assert!(misses.is_empty(), "{level:?}: {} mismatches:\n{}", misses.len(), list.join("\n"));
    rows
}

#[test]
fn every_job_shows_what_the_engine_reads_nfl() {
    let rows = check(Level::NFL, GAMES);
    // The lane's own case: a receiver's run block reads his run blocking,
    // and his tape shows it.
    let wr = rows.iter().find(|r| r.pos == Position::WR && r.role == Role::RunBlock).expect("receivers block");
    let i = Attr::RunBlocking.index();
    assert!(wr.snaps >= cue_check::ROW_MIN, "{} run blocks", wr.snaps);
    assert!(wr.moved[i] * 2 > wr.snaps, "his run blocking decides his blocks: {} of {}", wr.moved[i], wr.snaps);
    assert_eq!(wr.shown[i], wr.snaps, "and his tape shows it on every one");
}

#[test]
fn every_job_shows_what_the_engine_reads_fbs() {
    check(Level::FBS, GAMES);
}

#[test]
fn every_job_shows_what_the_engine_reads_hs() {
    check(Level::HS, GAMES);
}

/// Test-league games a level: enough for every job the tape names to pass
/// `ROW_MIN` snaps.
const GAMES: usize = 16;
