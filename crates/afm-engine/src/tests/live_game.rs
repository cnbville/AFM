//! Game day control (section 9): a live game you hand to your staff
//! plays exactly as the one-loop game; your calls and the officials work.

use crate::game::OffScheme;
use crate::game::live::{self, Ask, Input, LiveGame, Params, Settings, Situations, StopMode, TossChoice};
use crate::game::synthetic::synthetic_team;
use crate::game::{GameResult, GameSetup, play_game};
use crate::player::Level;

fn teams(level: Level, seed: u32) -> (crate::game::GameTeam, crate::game::GameTeam) {
    (
        synthetic_team("Home", level, 0.55, OffScheme::WestCoast, seed),
        synthetic_team("Away", level, 0.5, OffScheme::SpreadOption, seed.wrapping_add(77)),
    )
}

fn same(a: &GameResult, b: &GameResult) {
    assert_eq!(a.stats.score, b.stats.score);
    assert_eq!(a.stats.plays.len(), b.stats.plays.len());
    for (x, y) in a.stats.plays.iter().zip(&b.stats.plays) {
        assert_eq!(x.why, y.why);
        assert_eq!(x.yards, y.yards);
        assert_eq!(x.clock, y.clock);
    }
    assert_eq!(a.injuries.len(), b.injuries.len());
}

#[test]
fn a_delegated_live_game_matches_the_one_loop_game() {
    for (level, seed, year) in
        [(Level::NFL, 11u64, 0), (Level::FBS, 12, 2026), (Level::HS, 13, 2019), (Level::NFL, 14, 2026)]
    {
        let (home, away) = teams(level, seed as u32);
        // A season too: each kicker kicks at his season's form (minor bug
        // 364: the live game dropped the year and kicked at a year-0 form).
        let mut setup = GameSetup::new(&home, &away, level, seed);
        setup.year = year;
        assert_eq!(Params::of(&setup).setup(&home, &away).year, year, "the season goes with the game");
        let whole = play_game(&setup);
        for team in 0..2 {
            let settings = Settings { stop: StopMode::EverySnap, ..Settings::default() };
            let mut live = LiveGame::new(home.clone(), away.clone(), Params::of(&setup), team, settings);
            let mut stops = 0;
            let mut step = live.run();
            while step.pending.is_some() {
                stops += 1;
                assert!(stops < 2000, "the game never ends");
                step = live.answer(Input::Staff);
            }
            same(&whole, &step.result);
            assert!(stops > 40, "every snap of yours stops: {stops}");
            // The answers alone rebuild the game (a save mid-game).
            let mut again = live.clone();
            again.ctl.settings.stop = StopMode::Off;
            same(&whole, &again.run().result);
        }
    }
}

#[test]
fn your_calls_and_choices_change_the_game() {
    let level = Level::NFL;
    let (home, away) = teams(level, 21);
    let setup = GameSetup::new(&home, &away, level, 21);
    let whole = play_game(&setup);
    let settings = Settings { stop: StopMode::EverySnap, ..Settings::default() };
    let mut live = LiveGame::new(home.clone(), away.clone(), Params::of(&setup), 0, settings);
    let mut step = live.run();
    let mut kinds = Vec::new();
    let mut n = 0;
    while let Some(p) = step.pending.clone() {
        n += 1;
        kinds.push(p.ask);
        let input = match p.ask {
            Ask::Toss => Input::Toss(TossChoice::Receive),
            // Always the second choice from the box: the play caller's
            // next call.
            Ask::Snap if p.staff_fourth.is_none() && !p.off_options.is_empty() => {
                Input::Call { fourth: None, offense: Some(p.off_options[0]), defense: None }
            }
            Ask::Defense if !p.def_options.is_empty() => {
                Input::Call { fourth: None, offense: None, defense: Some(p.def_options[0]) }
            }
            _ => Input::Staff,
        };
        step = live.answer(input);
        assert!(n < 2000);
    }
    let r = step.result;
    let mine = r.stats.plays.iter().filter(|p| p.yours != 0).count();
    assert!(mine > 30, "your calls are on the record: {mine}");
    assert!(r.stats.plays.iter().any(|p| p.yours != 0 && !p.staff_call.is_empty()));
    assert_ne!(
        r.stats.plays.iter().map(|p| p.why.clone()).collect::<Vec<_>>(),
        whole.stats.plays.iter().map(|p| p.why.clone()).collect::<Vec<_>>()
    );
    assert!(kinds.contains(&Ask::Snap) && kinds.contains(&Ask::Defense) && kinds.contains(&Ask::Halftime));
    // The same answers give the same game again.
    let mut again = live.clone();
    again.ctl.settings.stop = StopMode::Off;
    same(&r, &again.run().result);
}

/// Your answer goes in where the last run stopped, without playing the game
/// up to it again: the same as in a game just loaded, which has to. Another
/// setting since then, and it finds the new stop first.
#[test]
fn an_answer_goes_in_where_the_game_waits() {
    let level = Level::FBS;
    let (home, away) = teams(level, 22);
    let setup = GameSetup::new(&home, &away, level, 22);
    let mut live = LiveGame::new(home.clone(), away.clone(), Params::of(&setup), 0, Settings::default());
    let loaded = |g: &LiveGame| crate::save::from_bytes::<LiveGame>(&rmp_serde::to_vec_named(g).unwrap()).unwrap();
    let mut step = live.run();
    let mut stops = 0;
    while step.pending.is_some() {
        stops += 1;
        match stops {
            // Every snap from here, then the third downs and the rest again.
            4 => live.ctl.settings.stop = StopMode::EverySnap,
            9 => live.ctl.settings.stop = StopMode::Situations,
            12 => live.ctl.take_next = true,
            _ => {}
        }
        let mut cold = loaded(&live);
        step = live.answer(Input::Staff);
        let other = cold.answer(Input::Staff);
        same(&step.result, &other.result);
        assert_eq!(live.ctl.inputs.len(), cold.ctl.inputs.len());
        assert_eq!(live.ctl.record_from, cold.ctl.record_from, "stop {stops}");
        assert_eq!(live.ctl.frontier, cold.ctl.frontier, "stop {stops}");
    }
    assert!(stops > 12, "{stops}");
}

/// Their foul on your touchdown stops the game for you in any quarter, and
/// goes where you say: on the try or on the kickoff.
#[test]
fn their_foul_on_your_touchdown_is_yours_to_place() {
    let level = Level::HS;
    // Only the decisions stop: each answer plays the game again.
    let situations = Situations {
        third_down: false,
        fourth_down: false,
        red_zone: false,
        goal_line: false,
        two_minute: false,
        decisions: true,
    };
    let settings = Settings { stop: StopMode::Situations, situations, ..Settings::default() };
    let (mut early, mut placed) = (false, 0);
    for seed in 0..240u64 {
        let (home, away) = teams(level, 5);
        let setup = GameSetup::new(&home, &away, level, seed);
        let mut live = LiveGame::new(home.clone(), away.clone(), Params::of(&setup), 0, settings);
        let mut step = live.run();
        while let Some(p) = step.pending.clone() {
            let Some(f) = p.td_foul else {
                step = live.answer(Input::Staff);
                continue;
            };
            assert_eq!(p.ask, Ask::Pat);
            assert!(f.yards > 0.0 && f.two_from < 3.0 && f.kick_from < 3.0);
            early |= p.view.quarter < 3;
            let mark = |r: &GameResult| {
                r.stats.plays.iter().rev().find(|x| x.why.contains("Flag on the touchdown")).map(|x| x.why.clone())
            };
            for on_try in [true, false] {
                let mut other = live.clone();
                let next = other.answer(Input::Pat { two: false, offense: None, on_try: Some(on_try) });
                let why = mark(&next.result).expect("the foul is written on the touchdown");
                if on_try {
                    assert!(why.contains(", taken on the try"), "{why}");
                } else {
                    assert!(!why.contains("on the try"), "{why}");
                }
            }
            placed += 1;
            step = live.answer(Input::Staff);
        }
        if early && placed >= 3 {
            return;
        }
    }
    panic!("no foul to place in 240 games: {placed}, one before the half: {early}");
}

/// A flag on your try is yours to answer: on their foul on a good kick the
/// point stays or comes off for a try for two from closer, and a try that
/// is played again is a kick or for two as you say.
#[test]
fn a_flag_on_your_try_is_yours_to_answer() {
    use crate::game::stats::{PlayType, try_no_play};
    let level = Level::NFL;
    let situations = Situations {
        third_down: false,
        fourth_down: false,
        red_zone: false,
        goal_line: false,
        two_minute: false,
        decisions: true,
    };
    let settings = Settings { stop: StopMode::Situations, situations, ..Settings::default() };
    let (mut kept, mut again) = (0, 0);
    for seed in 0..400u64 {
        let (home, away) = teams(level, 5);
        let setup = GameSetup::new(&home, &away, level, seed);
        // Your team's games with no such flag needn't be played stop by stop.
        let quick = play_game(&setup);
        if !quick
            .stats
            .plays
            .iter()
            .any(|p| p.offense == 0 && (try_no_play(p) || p.kind == PlayType::ExtraPoint && !p.penalties.is_empty()))
        {
            continue;
        }
        let mut live = LiveGame::new(home.clone(), away.clone(), Params::of(&setup), 0, settings);
        let mut step = live.run();
        while let Some(p) = step.pending.clone() {
            let Some(f) = p.try_foul else {
                step = live.answer(Input::Staff);
                continue;
            };
            assert_eq!(p.ask, Ask::Pat);
            assert!(p.td_foul.is_none() && !p.off_options.is_empty());
            let n = step.result.stats.plays.len();
            // The plays after your answer. The next try can draw a flag of
            // its own and stop the game before it is in the book (a good
            // kick, their foul): the staff answers that one.
            let next = |two: bool| {
                let mut on = live.clone();
                let mut r = on.answer(Input::Pat { two, offense: None, on_try: None });
                while r.result.stats.plays.len() == n && r.pending.is_some() {
                    r = on.answer(Input::Staff);
                }
                r.result.stats.plays[n..].to_vec()
            };
            let (went, not) = (next(true), next(false));
            if f.good {
                kept += 1;
                assert!(f.theirs && !f.two);
                // From inside the 2, unless a flag before it on the same try
                // (yours) had moved the ball back.
                let flagged = step.result.stats.plays.last().is_some_and(try_no_play);
                assert!(flagged || f.two_from < 2.0, "{f:?}");
                // Taken off, then the two from closer; or the point stands.
                assert!(try_no_play(&went[0]) && went[0].nullified && !went[0].kick_good, "{}", went[0].why);
                assert_eq!(went[1].yardline_100, f.two_from);
                assert!(not[0].kind == PlayType::ExtraPoint && not[0].kick_good && !not[0].nullified);
            } else {
                again += 1;
                assert_eq!(went[0].yardline_100, f.two_from);
                assert!(went[0].kind == PlayType::TwoPoint || try_no_play(&went[0]));
                assert!(not[0].kind == PlayType::ExtraPoint || try_no_play(&not[0]));
            }
            step = live.answer(Input::Staff);
        }
        if kept >= 2 && again >= 2 {
            return;
        }
    }
    panic!("good kicks with a flag {kept}, tries played again {again}");
}

#[test]
fn a_timeout_stops_the_clock_and_the_snap_asks_again() {
    let level = Level::FBS;
    let (home, away) = teams(level, 31);
    let setup = GameSetup::new(&home, &away, level, 31);
    let settings = Settings { stop: StopMode::EverySnap, ..Settings::default() };
    let params = Params::of(&setup);
    let mut live = LiveGame::new(home.clone(), away.clone(), params, 1, settings);
    let mut step = live.run();
    // Play to the first snap of yours with the clock running.
    let mut guard = 0;
    while let Some(p) = &step.pending {
        guard += 1;
        assert!(guard < 500);
        if matches!(p.ask, Ask::Snap | Ask::Defense) && p.view.running && p.view.timeouts[1] == 3 {
            break;
        }
        step = live.answer(Input::Staff);
    }
    let before = step.pending.clone().expect("a running-clock snap");
    step = live.answer(Input::Timeout);
    let after = step.pending.clone().expect("the same snap asks again");
    assert_eq!(after.view.plays, before.view.plays);
    assert_eq!(after.view.timeouts[1], 2);
    assert!(!after.view.running);
    assert!(step.result.log.iter().any(|l| l.2.contains("Your timeout")));
    // The seconds run off since the play ended come back, less the moment
    // the sideline takes to call it (minor bug 407); none run off before
    // the first snap after a kick.
    assert!(after.view.clock >= before.view.clock, "{} -> {}", before.view.clock, after.view.clock);
}

/// The officials over many games: close calls, wrong rulings, reviews and
/// challenges at about real NFL rates.
#[test]
fn officials_make_mistakes_and_replay_fixes_some() {
    let level = Level::NFL;
    let (mut close, mut wrong, mut challenges, mut won, mut booth, mut booth_rev, mut left_wrong) =
        (0, 0, 0, 0, 0, 0, 0);
    let games = 120;
    for g in 0..games {
        let (home, away) = teams(level, 400 + g);
        let r = play_game(&GameSetup::new(&home, &away, level, 900 + g as u64));
        for p in &r.stats.plays {
            if let Some(o) = &p.officiating {
                close += 1;
                wrong += o.wrong as u32;
                match o.reviewer {
                    live::Reviewer::Challenge(_) => {
                        challenges += 1;
                        won += o.overturned as u32;
                    }
                    live::Reviewer::Booth => {
                        booth += 1;
                        booth_rev += o.overturned as u32;
                    }
                    _ => {}
                }
                if o.wrong && !o.overturned {
                    left_wrong += 1;
                }
            }
        }
    }
    let per = |x: u32| x as f64 / games as f64;
    eprintln!(
        "per game: noted {:.2}, wrong {:.2}, challenges {:.2} (won {:.0}%), booth {:.2} (reversed {:.0}%), wrong left {:.2}",
        per(close),
        per(wrong),
        per(challenges),
        100.0 * won as f64 / challenges.max(1) as f64,
        per(booth),
        100.0 * booth_rev as f64 / booth.max(1) as f64,
        per(left_wrong)
    );
    assert!((0.5..1.4).contains(&per(wrong)), "wrong rulings a game");
    assert!((0.2..0.9).contains(&per(challenges)), "challenges a game");
    let rate = won as f64 / challenges.max(1) as f64;
    assert!((0.2..0.65).contains(&rate), "challenges won");
}

#[test]
fn the_toss_winner_chooses_and_high_school_has_no_replay() {
    let level = Level::HS;
    let (home, away) = teams(level, 41);
    let r = play_game(&GameSetup::new(&home, &away, level, 41));
    assert!(r.toss.is_some());
    assert!(r.stats.plays.iter().filter_map(|p| p.officiating.as_ref()).all(|o| o.reviewer == live::Reviewer::None));
    assert_eq!(live::Replay::of(Level::NFL, 1998).challenges, 0);
    assert_eq!(live::Replay::of(Level::NFL, 2010).challenges, 2);
    assert!(live::Replay::of(Level::NFL, 2024).assist);
    assert!(live::Replay::of(Level::FBS, 2020).booth_all);
    // College's second challenge came in 2026, with a third after one win;
    // the NFL's third needed two wins to 2023 and one from 2024.
    let of = |l: Level, y: i32| (live::Replay::of(l, y).challenges, live::Replay::of(l, y).third_after);
    assert_eq!([of(Level::FBS, 2025), of(Level::FBS, 2026), of(Level::SmallCollege, 2027)], [(1, 0), (2, 1), (2, 1)]);
    assert_eq!([of(Level::NFL, 2003), of(Level::NFL, 2023), of(Level::NFL, 2024)], [(2, 0), (2, 2), (2, 1)]);
}

/// Sideline words never stack (lane J24): at a stoppage one word comes to
/// you, the costliest by the play's expected points; the others' position
/// coaches have theirs before the snap, and the feed shows what they said.
#[test]
fn one_sideline_word_comes_to_you_at_a_stoppage() {
    use crate::game::live::Situations;
    let level = Level::FBS;
    let only_words = Situations {
        third_down: false,
        fourth_down: false,
        red_zone: false,
        goal_line: false,
        two_minute: false,
        decisions: true,
    };
    // The first game from `J24_SEED` on with three words waiting at one
    // stoppage: which seed has one moves whenever the engine's games do.
    for seed in J24_SEED..J24_SEED + J24_SEEDS {
        let (home, away) = teams(level, seed);
        let setup = GameSetup::new(&home, &away, level, seed as u64);
        for team in 0..2 {
            let settings = Settings { stop: StopMode::Situations, situations: only_words, ..Settings::default() };
            let mut live = LiveGame::new(home.clone(), away.clone(), Params::of(&setup), team, settings);
            let mut step = live.run();
            let mut guard = 0;
            let mut stack: Option<(u32, Vec<u32>, u32)> = None;
            let mut after_word = false;
            while let Some(p) = step.pending.clone() {
                guard += 1;
                assert!(guard < 400, "the game never ends");
                assert!(p.words.len() <= 1, "one word at a stoppage, not {}", p.words.len());
                if after_word {
                    // The same snap asks again only if it stops for
                    // something else, and never with another word.
                    after_word = false;
                    if p.view.plays == stack.as_ref().unwrap().2 {
                        assert!(p.words.is_empty(), "another word at the same stoppage");
                    }
                }
                let input = match p.words.first() {
                    Some(w) if stack.is_none() && w.others.len() >= 2 => {
                        stack = Some((w.id, w.others.clone(), p.view.plays));
                        after_word = true;
                        Input::Word { id: w.id, pick: w.staff }
                    }
                    _ => Input::Staff,
                };
                step = live.answer(input);
            }
            if let Some((id, others, _)) = stack {
                let r = &step.result;
                let yours: Vec<_> = r.talks.words.iter().filter(|n| n.yours).collect();
                assert!(yours.iter().any(|n| n.id == id), "your word was given");
                for o in &others {
                    assert!(
                        r.talks.words.iter().any(|n| n.id == *o && !n.yours),
                        "his position coach had the word with #{o}"
                    );
                    let tag = format!("#{o} came off after");
                    assert!(
                        r.log.iter().any(|l| l.2.starts_with(&tag) && l.2.contains("His position coach")),
                        "the feed shows what was said to #{o}"
                    );
                }
                // Your word never shows in the feed: each line about him is
                // a word his position coach gave him, for a later mistake.
                let tag = format!("#{id} came off after");
                let lines = r.log.iter().filter(|l| l.2.starts_with(&tag)).count();
                let staff = r.talks.words.iter().filter(|n| n.id == id && !n.yours).count();
                assert_eq!(lines, staff, "your word to #{id} shows in the feed");
                return;
            }
        }
    }
    panic!("no stoppage with three words waiting in seeds {J24_SEED} to {}", J24_SEED + J24_SEEDS - 1);
}

/// Where the search for a game with three of your players waiting for a word
/// at one stoppage starts, and how many seeds it tries (502 had one on
/// 2026-12-06; after the lineman footwork lane's changed games it no longer
/// did).
const J24_SEED: u32 = 502;
const J24_SEEDS: u32 = 40;

/// Your own lineup during a game (game day topics 5 and 8, `game::pull`):
/// the man you sit is off the field, the one you name plays, and he comes
/// back when you say so or when his series is over. The answers alone
/// rebuild the game.
#[test]
fn you_change_quarterbacks_and_rest_a_back_during_the_game() {
    // A backup lost for the game before halftime brings the man you sat back
    // in on his own: the next game.
    assert!((21..27).any(changes_during_the_game), "every backup got hurt");
}

/// One game with your changes; false when the man you put in, or the one
/// you sat, got hurt.
fn changes_during_the_game(seed: u64) -> bool {
    use crate::game::pull::{Change, Span, State, Why};
    use crate::positions::Position;
    let level = Level::NFL;
    let (home, away) = teams(level, seed as u32);
    let setup = GameSetup::new(&home, &away, level, seed);
    let settings = Settings { stop: StopMode::EverySnap, ..Settings::default() };
    let mut live = LiveGame::new(home.clone(), away.clone(), Params::of(&setup), 0, settings);
    let mut step = live.run();
    let (mut qbs, mut rb, mut again, mut filled) = (None, None, false, false);
    while let Some(p) = step.pending.clone() {
        let first = |pos: Position, skip: usize| {
            p.men.iter().filter(|m| m.pos == pos && m.state == State::Up).nth(skip).map(|m| m.id)
        };
        // The man you sat plays only while the man you put in is hurt.
        if let (Ask::Snap, Some((one, two)), false) = (p.ask, qbs, again) {
            let state = |id: u32| p.men.iter().find(|m| m.id == id).unwrap().state;
            let hurt = state(two) == State::Out;
            assert_eq!(state(one), if hurt { State::Up } else { State::Sat });
            filled |= hurt;
        }
        let input = match p.ask {
            Ask::Snap if qbs.is_none() => {
                let pair = (first(Position::QB, 0).unwrap(), first(Position::QB, 1).unwrap());
                qbs = Some(pair);
                Input::Lineup(Change::Swap { out: pair.0, inn: Some(pair.1), span: Span::Game, why: Why::Struggling })
            }
            Ask::Snap if rb.is_none() => {
                let id = first(Position::RB, 0).unwrap();
                rb = Some((id, step.result.stats.team[0].drives));
                Input::Lineup(Change::Swap { out: id, inn: None, span: Span::Series, why: Why::Rest })
            }
            Ask::Halftime if !again => {
                again = true;
                let (one, two) = qbs.unwrap();
                if p.men.iter().any(|m| (m.id == one || m.id == two) && m.state == State::Out) {
                    return false;
                }
                let qb = |m: &&crate::game::pull::Man| m.pos == Position::QB;
                assert!(
                    p.men.iter().any(|m| m.id == one && m.state == State::Sat),
                    "seed {seed}, {one} for {two}: {:?}\n{:?}",
                    p.men.iter().filter(qb).map(|m| (m.id, m.state)).collect::<Vec<_>>(),
                    step.result.stats.subs
                );
                Input::Lineup(Change::Back { id: one })
            }
            _ => Input::Staff,
        };
        step = live.answer(input);
    }
    let s = &step.result.stats;
    let (one, two) = qbs.unwrap();
    let by = |id: u32, half: bool| {
        s.plays.iter().filter(|r| r.offense == 0 && r.passer == Some(id) && (r.quarter <= 2) == half).count()
    };
    assert!(filled || by(one, true) == 0, "the man you sat threw in the first half");
    assert!(by(two, true) > 5, "the man you put in never played");
    assert!(by(one, false) > 5, "he never came back");
    let qb = s.subs.iter().find(|n| n.out == one).expect("your change is on the record");
    assert!(qb.yours && qb.inn == Some(two) && qb.back.is_some());
    let (rb, _) = rb.unwrap();
    let rest = s.subs.iter().find(|n| n.out == rb && n.why == Why::Rest).unwrap();
    let back = rest.back.expect("he comes back after his series");
    let on = |r: &&crate::game::stats::PlayRecord| r.offense == 0 && r.on_field[0].contains(&rb);
    assert!(s.plays.iter().filter(|r| r.n > rest.play && r.n <= back).filter(on).count() == 0);
    assert!(s.plays.iter().filter(|r| r.n > back).filter(on).count() > 0);
    let mut again = live.clone();
    again.ctl.settings.stop = StopMode::Off;
    same(&step.result, &again.run().result);
    true
}

/// Your staff's own change waits for you at a stop: leave the snap to the
/// staff and it's made, keep him in and it isn't. A man who was sat for the
/// game stays off the field, on every team, as long as anyone else at his
/// position can go: a field goal's wall takes three tight ends, so the last
/// one left blocks on it, sat or not. And while the man who took his place is
/// hurt, he fills in for him (`Side::covers`).
#[test]
fn your_staff_asks_before_it_benches_a_man() {
    use crate::game::pull::{Change, Span};
    let level = Level::FBS;
    let (mut asked, mut sat) = (false, 0);
    for seed in 0..60u64 {
        let (home, away) = teams(level, 300 + seed as u32);
        let setup = GameSetup::new(&home, &away, level, 900 + seed);
        let whole = play_game(&setup);
        for n in whole.stats.subs.iter().filter(|n| n.span == Span::Game && n.back.is_none() && n.inn.is_some()) {
            sat += 1;
            let later = |r: &&crate::game::stats::PlayRecord| r.n > n.play + 1 && r.garbage[n.team as usize] == 0;
            let side = |r: &crate::game::stats::PlayRecord| (r.offense != n.team as usize) as usize;
            let men = if n.team == 0 { &home.players } else { &away.players };
            let pos = men.iter().find(|p| p.id == n.out).unwrap().position;
            let hurt = |id: u32, at: u32| {
                whole
                    .stats
                    .plays
                    .iter()
                    .filter(|r| r.n < at)
                    .flat_map(|r| &r.injuries)
                    .any(|i| i.id == id && !i.plays_on)
            };
            let needed = |r: &crate::game::stats::PlayRecord| {
                men.iter()
                    .filter(|p| p.position == pos && p.id != n.out)
                    .all(|p| r.on_field[side(r)].contains(&p.id) || hurt(p.id, r.n))
            };
            let covers = |r: &crate::game::stats::PlayRecord| hurt(n.inn.unwrap(), r.n);
            let played = |r: &&crate::game::stats::PlayRecord| r.on_field[side(r)].contains(&n.out);
            let on = whole.stats.plays.iter().filter(later).filter(played).filter(|r| !needed(r) && !covers(r)).count();
            assert_eq!(on, 0, "{:?} is on the field after he was sat", n);
        }
        if asked || !whole.stats.subs.iter().any(|n| n.team == 0) {
            continue;
        }
        let settings = Settings { stop: StopMode::EverySnap, ..Settings::default() };
        let mut live = LiveGame::new(home.clone(), away.clone(), Params::of(&setup), 0, settings);
        let mut step = live.run();
        while let Some(p) = step.pending.clone() {
            if let Some(o) = p.offers.first().copied() {
                asked = true;
                let before = step.result.stats.subs.len();
                let mut stay = live.clone();
                let kept = stay.answer(Input::Lineup(Change::Keep { id: o.out }));
                let open = kept.pending.expect("the same snap asks again");
                assert!(open.offers.iter().all(|x| x.out != o.out));
                assert_eq!(kept.result.stats.subs.len(), before);
                let made = live.answer(Input::Staff);
                let n = made.result.stats.subs.iter().find(|n| n.out == o.out).expect("your staff made it");
                assert!(!n.yours && n.inn == o.inn);
                break;
            }
            step = live.answer(Input::Staff);
        }
    }
    assert!(asked, "no staff wanted a change in sixty games");
    assert!(sat > 0);
}
