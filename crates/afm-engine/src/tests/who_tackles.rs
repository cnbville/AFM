//! Who makes the tackle ("Who ends the runs and the catches" in
//! `docs/match-engine.md`): the front fills its gaps, the safeties fit
//! behind it, and the rush runs to a thrown ball.

use crate::game::flow::{PracticeSnap, practice_film, practice_snaps};
use crate::game::roster::{GameTeam, OffScheme};
use crate::game::scrimmage::Drill;
use crate::game::sim::Frame;
use crate::game::synthetic::synthetic_team;
use crate::player::Level;
use crate::positions::Position;

/// The line of scrimmage every snap here starts from, in field yards.
const LINE: f64 = 35.0;

/// Two NFL teams of the test league, the same two for one seed.
fn teams(seed: u32) -> (GameTeam, GameTeam) {
    let team = |name, seed| synthetic_team(name, Level::NFL, 0.0, OffScheme::WideZone, seed);
    (team("A", seed), team("B", seed + 11))
}

fn first_down(run: bool) -> PracticeSnap {
    PracticeSnap {
        down: 1,
        togo: 10.0,
        yardline_100: 100.0 - LINE,
        half_left: 1800.0,
        run: Some(run),
        drill: Drill::Team,
    }
}

/// How far past the line a man stands, not a number when he isn't there.
fn depth(f: &Frame, id: u32) -> f64 {
    f.players.iter().find(|p| p.0 == id).map_or(f64::NAN, |p| f64::from(p.1) - LINE)
}

/// Two hundred first-down runs with each one's frames and its runner.
fn runs(a: &GameTeam, b: &GameTeam) -> Vec<(Vec<Frame>, u32)> {
    let (stats, film) = practice_film(a, b, Level::NFL, &vec![first_down(true); 200], 5, true);
    let seen = stats.plays.iter().zip(film);
    seen.filter_map(|(play, frames)| Some((frames?, play.carrier?))).collect()
}

/// A linebacker fills his gap and comes at the runner in it. Every
/// linebacker used to follow the back at one depth until he had crossed the
/// line, so linebackers ended 21% of the runs (real 28%), and with the line
/// holding its ground those who filled far and came late 24%.
#[test]
fn linebackers_fill_their_gaps_and_end_their_share_of_the_runs() {
    let (mut deep, mut tackled, mut theirs) = (Vec::new(), 0, 0);
    for seed in 11..15 {
        let (a, b) = teams(seed);
        let lb = |id: u32| b.players.iter().any(|p| p.id == id && p.position == Position::LB);
        let (stats, film) = practice_film(&a, &b, Level::NFL, &vec![first_down(true); 200], 5, true);
        for (play, frames) in stats.plays.iter().zip(film) {
            if let Some(&first) = play.tacklers.first() {
                tackled += 1;
                theirs += u32::from(lb(first));
            }
            let (Some(frames), Some(runner)) = (frames, play.carrier) else { continue };
            let Some(f) = frames.iter().find(|f| depth(f, runner) > -1.0) else { continue };
            let backers = f.players.iter().filter(|p| lb(p.0)).map(|p| f64::from(p.1) - LINE);
            deep.push(backers.fold(f64::INFINITY, f64::min));
        }
    }
    let depth = deep.iter().sum::<f64>() / deep.len() as f64;
    println!(
        "{} runs, the nearest linebacker {depth:.2} yards past the line, {theirs} of {tackled} theirs",
        deep.len()
    );
    assert!(deep.len() > 600, "{} runs came to the line", deep.len());
    assert!((1.0..2.5).contains(&depth), "the nearest linebacker {depth:.2} yards past the line");
    assert!(theirs * 4 > tackled, "linebackers ended {theirs} of {tackled} runs");
}

/// A safety stays behind the front until the runner is through it. One
/// rolled down near the line used to lose his run fit on the way to it and
/// run at the line at full speed.
#[test]
fn a_safety_from_depth_lets_the_runner_come_through_the_line() {
    let (mut seen, mut early) = (0, 0);
    for seed in [11, 51, 71] {
        let (a, b) = teams(seed);
        for (frames, runner) in runs(&a, &b) {
            for p in b.players.iter().filter(|p| p.position == Position::S) {
                if !(6.0..14.0).contains(&depth(&frames[0], p.id)) {
                    continue;
                }
                seen += 1;
                early += u32::from(frames.iter().take_while(|f| depth(f, runner) < 0.0).any(|f| depth(f, p.id) < 2.5));
            }
        }
    }
    assert!(seen > 450, "{seen} safeties lined up 6 to 14 yards deep");
    assert!(early * 30 < seen, "{early} of {seen} safeties beat the runner to the line");
}

/// Once the ball is thrown the rush is over and the rushers run to it. A
/// rusher used to stay in his block to the whistle, so the front hardly
/// ever ran down a catch.
#[test]
fn rushers_leave_their_blocks_for_a_thrown_ball() {
    let (a, b) = teams(11);
    let stats = practice_snaps(&a, &b, Level::NFL, &vec![first_down(false); 600], 5);
    let (mut blocks, mut late) = (0, 0);
    for r in stats.plays.iter().filter(|r| r.complete && r.duration > r.time_to_throw + 3.0) {
        for block in r.blocks.iter().filter(|b| b.2) {
            blocks += 1;
            late += u32::from(block.4 > r.time_to_throw + 1.5);
        }
    }
    assert!(blocks > 100, "{blocks} pass blocks on long catches");
    assert!(late * 5 < blocks, "{late} of {blocks} pass blocks went on long after the throw");
}
