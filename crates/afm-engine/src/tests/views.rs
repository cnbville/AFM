//! The frames the 2D and 3D views read (later extras topics 2 and 3): the
//! poses, actions and ball height are output only, and a kept game plays
//! again exactly from its seed.

use crate::game::live::{Ask, Input, LiveGame, Params, Settings, StopMode};
use crate::game::pose::{Act, BallMode, NONE};
use crate::game::synthetic::synthetic_league;
use crate::game::{GameResult, GameSetup, PlayType, ReplaySetup, play_game};
use crate::player::Level;

fn j<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap()
}

/// The same game: play log, score, totals, every player's line (sorted, as
/// they sit in hash maps), injuries, trust and decisions.
fn same_game(a: &GameResult, b: &GameResult) -> bool {
    let lines = |r: &GameResult| {
        r.stats
            .players
            .iter()
            .map(|m| m.iter().map(|(k, v)| (*k, j(v))).collect::<std::collections::BTreeMap<_, _>>())
            .collect::<Vec<_>>()
    };
    j(&a.stats.plays) == j(&b.stats.plays)
        && a.stats.score == b.stats.score
        && j(&a.stats.team) == j(&b.stats.team)
        && lines(a) == lines(b)
        && j(&a.injuries) == j(&b.injuries)
        && j(&a.trust) == j(&b.trust)
        && a.decisions == b.decisions
}

/// Recording frames (with every pose, action and the ball's height) never
/// changes a game: the same seed gives the same play log, injuries and
/// trust with frames on or off, at every level.
#[test]
fn frames_are_output_only() {
    for (level, seed) in [(Level::NFL, 11), (Level::FBS, 12), (Level::HS, 13)] {
        let teams = synthetic_league(level, 8, seed);
        for g in 0..6u64 {
            let (h, a) = ((g * 3) as usize % 8, (g * 5 + 1) as usize % 8);
            let a = if a == h { (a + 1) % 8 } else { a };
            let mut s = GameSetup::new(&teams[h], &teams[a], level, 4_400_001 + g * 7919);
            let off = play_game(&s);
            s.record = true;
            let on = play_game(&s);
            assert!(same_game(&off, &on), "{level:?} game {g}: recording frames changed the game");
            assert!(off.frames.is_empty() && !on.frames.is_empty());
        }
    }
}

/// A game kept for watching (your games) plays again snap for snap from
/// its packed setup, with or without frames.
#[test]
fn a_kept_game_replays_exactly() {
    let teams = synthetic_league(Level::FBS, 4, 21);
    let mut s = GameSetup::new(&teams[0], &teams[1], Level::FBS, 9_001);
    s.keep = true;
    s.kickoff = 19.5;
    let first = play_game(&s);
    let kept = first.replay.as_ref().expect("the setup is kept");
    let packed = kept.pack();
    assert!(packed.len() < 120_000, "packed setup is {} bytes", packed.len());
    let back = ReplaySetup::unpack(&packed).expect("unpacks");
    assert_eq!(back.kickoff, 19.5);
    let again = back.play(false);
    assert!(same_game(&first, &again), "the replay is a different game");
    let film = back.play(true);
    assert!(same_game(&first, &film), "the replay with frames is a different game");
}

/// A punt is booked to where its returner got it, off the bounce as in the
/// air: its line less its distance is where the film finds him. The film's
/// first frame is a tick (0.1 s) later, and by then a man who muffed it may
/// lie on the ball where it popped to, at most 1.2 yards off (`MUFF_POP`,
/// `MUFF_CARRY`).
#[test]
fn a_punt_is_booked_to_where_he_got_it() {
    use rayon::prelude::*;
    let teams = synthetic_league(Level::FBS, 4, 31);
    let off: Vec<(f64, bool)> = (0..24u64)
        .into_par_iter()
        .flat_map_iter(|g| {
            let mut s = GameSetup::new(&teams[g as usize % 4], &teams[(g as usize + 1) % 4], Level::FBS, 177 + g);
            s.record = true;
            let r = play_game(&s);
            let mut off = Vec::new();
            for (n, frames) in &r.frames {
                let rec = r.stats.plays.iter().find(|p| p.n == *n).expect("frames belong to a logged play");
                if let (PlayType::Punt, false, Some(id)) = (rec.kind, rec.blocked, rec.returner) {
                    let at = frames[0].players.iter().find(|p| p.0 == id).expect("the returner is on the film").1;
                    off.push((at as f64 + rec.kick_distance - rec.yardline_100, rec.tend.muffed));
                }
            }
            off
        })
        .collect();
    assert!(off.len() > 20, "{} punts brought back", off.len());
    let wrong: Vec<_> = off.iter().filter(|(x, muffed)| x.abs() >= if *muffed { 1.2 } else { 0.5 }).collect();
    assert!(wrong.is_empty(), "{} of {} punts booked off their line: {wrong:.1?}", wrong.len(), off.len());
}

/// The frames say what bodies do: every recorded snap has a pose for each
/// player, kick returns and blocked kicks are kept too, a pass shows the
/// throw and the catch, blocks name their man, and a deep ball rises well
/// above the players.
#[test]
fn frames_carry_poses_actions_and_ball_height() {
    let teams = synthetic_league(Level::NFL, 4, 31);
    let mut acts = [0usize; 18];
    let (mut deep_peak, mut kicks, mut snaps) = (0.0f32, 0, 0);
    // Six games: a pass of 30 air yards comes less than once a game.
    for g in 0..6u64 {
        let mut s = GameSetup::new(&teams[g as usize % 4], &teams[(g as usize + 1) % 4], Level::NFL, 77 + g);
        s.record = true;
        let r = play_game(&s);
        for (n, frames) in &r.frames {
            let rec = r.stats.plays.iter().find(|p| p.n == *n).expect("frames belong to a logged play");
            // A return's frames start where the ball comes down, and a
            // blocked kick's where it comes loose (engine gaps lane EG3: the
            // live ball is tracked), not at a snap; so do a kick's that a
            // flag during it wiped out (engine gaps item 21: the down is
            // played again, but the kick was played and filmed).
            let kick = matches!(rec.kind, PlayType::Kickoff | PlayType::Punt)
                || (matches!(rec.kind, PlayType::FieldGoal | PlayType::ExtraPoint) && rec.blocked)
                || crate::game::stats::kick_no_play(rec);
            // A fielded punt's frames start with its returner at the catch,
            // its distance short of its line, whoever has the ball (a muffed
            // one's is loose off his hands, engine gaps item 20): the film
            // room draws a punt from its line, and one a flag wiped out
            // keeps no distance in the book.
            if rec.kind == PlayType::Punt && !rec.blocked {
                let id = rec.returner.expect("a filmed punt that wasn't blocked was fielded");
                let at = frames[0].players.iter().find(|p| p.0 == id).expect("the returner is on the film").1 as f64;
                let off = at + rec.kick_distance - rec.yardline_100;
                assert!(off.abs() < 0.5, "play {}: the returner starts {off:.1} yards off the punt's line", rec.n);
            }
            if kick {
                kicks += 1;
            } else {
                snaps += 1;
                assert!(
                    frames[0].poses.iter().all(|p| p.act == Act::Stance),
                    "everyone is set at the snap: play {} ({:?})",
                    rec.n,
                    rec.kind
                );
            }
            for f in frames {
                assert_eq!(f.poses.len(), f.players.len());
                for p in &f.poses {
                    acts[p.act as usize] += 1;
                    if matches!(p.act, Act::Block | Act::Engaged | Act::Tackle) {
                        assert!(p.with != NONE && (p.with as usize) < f.players.len(), "{:?} names his man", p.act);
                    }
                    assert!(p.face.is_finite());
                }
                if f.ball_mode == BallMode::Held {
                    assert!((f.holder as usize) < f.players.len());
                }
                assert!(
                    f.ball_z >= 0.0 && f.ball_z < 30.0,
                    "play {} ({:?}, {:.0} air yards): the ball is {:.1} yards up",
                    rec.n,
                    rec.kind,
                    rec.air_yards,
                    f.ball_z
                );
            }
            if rec.kind == PlayType::Pass && rec.air_yards >= 30.0 {
                deep_peak = deep_peak.max(frames.iter().map(|f| f.ball_z).fold(0.0, f32::max));
            }
        }
    }
    assert!(snaps > 300 && kicks > 20, "{snaps} snaps and {kicks} kick returns recorded");
    for a in [Act::Run, Act::Block, Act::Engaged, Act::Rush, Act::Cover, Act::Pocket, Act::Throw, Act::Catch] {
        assert!(acts[a as usize] > 0, "no frame shows {}", a.name());
    }
    for a in [Act::Carry, Act::Tackle, Act::Fall, Act::Down] {
        assert!(acts[a as usize] > 0, "no frame shows {}", a.name());
    }
    // A 30-yard throw is in the air about 1.5 seconds: gravity lifts it
    // about 3 yards above the line from hand to hands.
    assert!(deep_peak > 4.0, "a deep ball peaks at {deep_peak:.1} yards");
}

/// A game you called live on game day keeps your answers with its setup,
/// so its film is the game you played, every call of yours included.
#[test]
fn a_game_played_live_replays_with_your_calls() {
    let teams = synthetic_league(Level::NFL, 4, 41);
    let setup = GameSetup::new(&teams[0], &teams[1], Level::NFL, 5_150);
    let settings = Settings { stop: StopMode::EverySnap, ..Settings::default() };
    let mut live = LiveGame::new(teams[0].clone(), teams[1].clone(), Params::of(&setup), 1, settings);
    let mut step = live.run();
    let mut n = 0;
    while let Some(p) = step.pending.clone() {
        n += 1;
        assert!(n < 2000, "the game never ends");
        // Your own calls on the first half, the staff's after.
        let input = match p.ask {
            Ask::Snap if p.view.quarter <= 2 && p.staff_fourth.is_none() && !p.off_options.is_empty() => {
                Input::Call { fourth: None, offense: Some(p.off_options[0]), defense: None }
            }
            Ask::Defense if p.view.quarter <= 2 && !p.def_options.is_empty() => {
                Input::Call { fourth: None, offense: None, defense: Some(p.def_options[0]) }
            }
            _ => Input::Staff,
        };
        step = live.answer(input);
    }
    let played = live.finish();
    assert!(played.stats.plays.iter().filter(|p| p.yours != 0).count() > 20, "your calls are on the record");
    let kept = played.replay.as_ref().expect("a finished live game keeps its setup");
    let back = ReplaySetup::unpack(&kept.pack()).expect("unpacks");
    assert!(back.live.is_some(), "the answers are kept");
    assert!(same_game(&played, &back.play(false)), "the replay is a different game");
    assert!(same_game(&played, &back.play(true)), "the film is a different game");
    // Without the answers it is the staff's game, not the one you played.
    let mut staff = back.clone();
    staff.live = None;
    assert!(!same_game(&played, &staff.play(false)));
}
