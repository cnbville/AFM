//! The weather turning during a game (`calendar::sky`, `Game::sky_turns`):
//! rain that starts, lightning that stops play, and a game that can't
//! finish the same night.

use crate::calendar::sky::{Resume, Sky, Turn};
use crate::game::live::{Ask, Input, LiveGame, Params, Settings, StopMode};
use crate::game::replay::ReplaySetup;
use crate::game::stats::Finish;
use crate::game::synthetic::synthetic_team;
use crate::game::{GameResult, GameSetup, GameTeam, OffScheme, play_game};
use crate::player::Level;
use crate::same::Same;

fn teams(level: Level, seed: u32, strong: f64, weak: f64) -> (GameTeam, GameTeam) {
    (
        synthetic_team("Home", level, strong, OffScheme::WestCoast, seed),
        synthetic_team("Away", level, weak, OffScheme::SpreadOption, seed.wrapping_add(77)),
    )
}

fn sky(turns: &[Turn]) -> Sky {
    let mut s = Sky::default();
    for (slot, t) in s.turns.iter_mut().zip(turns) {
        *slot = Some(*t);
    }
    s
}

fn rain(at: f64) -> Turn {
    Turn { at, temperature: 52.0, wind: 14.0, wind_along: -0.6, rain: true, ..Turn::default() }
}

/// The same game, play for play (a live game also keeps its line chart, so
/// whole records aren't compared).
fn same(what: &str, a: &GameResult, b: &GameResult) {
    let key = |r: &GameResult| -> Vec<(u32, String, u64, u64)> {
        r.stats.plays.iter().map(|p| (p.n, p.why.clone(), p.yards.same_bits(), p.clock.same_bits())).collect()
    };
    let (x, y) = (key(a), key(b));
    let first = x.iter().zip(&y).find(|(p, q)| p != q);
    assert!(x.len() == y.len() && first.is_none(), "{what}: {} and {} plays, {first:?}", x.len(), y.len());
    assert_eq!(a.stats.score, b.stats.score, "{what}");
    assert_eq!(a.stats.skies, b.stats.skies, "{what}");
}

/// The first play the two games differ on.
fn parts(a: &GameResult, b: &GameResult) -> u32 {
    let text = |r: &GameResult, i: usize| r.stats.plays.get(i).map(|p| serde_json::to_string(p).unwrap());
    (0..).find(|&i| text(a, i) != text(b, i)).unwrap() as u32 + 1
}

#[test]
fn rain_that_starts_in_the_second_quarter_leaves_the_first_alone() {
    for (level, seed) in [(Level::NFL, 3u64), (Level::FBS, 4), (Level::HS, 5)] {
        let (home, away) = teams(level, seed as u32, 0.55, 0.5);
        let mut setup = GameSetup::new(&home, &away, level, seed);
        let dry = play_game(&setup);
        assert!(dry.stats.skies.is_empty());
        // Weather due after the game is over never comes.
        setup.sky = sky(&[rain(3.0)]);
        same("rain after the game", &dry, &play_game(&setup));
        setup.sky = sky(&[rain(0.3)]);
        let wet = play_game(&setup);
        let note = wet.stats.skies[0];
        let first = wet.stats.plays.iter().find(|p| p.n == note.from).unwrap();
        assert_eq!(first.quarter, 2, "{level:?}");
        assert!(parts(&dry, &wet) >= note.from, "{level:?}: the game before the rain is the same");
        assert!(wet.log.iter().any(|l| l.0 + 1 == note.from && l.2.starts_with("It starts to rain.")), "{:?}", wet.log);
        assert!(!wet.stats.weather_at(note.from - 1, setup.cond).rain);
        assert!(wet.stats.weather_at(note.from, setup.cond).rain);
        // Played live by the staff and watched back, it is the same game.
        let settings = Settings { stop: StopMode::Off, ..Settings::default() };
        let mut live = LiveGame::new(home.clone(), away.clone(), Params::of(&setup), 0, settings);
        same("live", &wet, &live.run().result);
        let film = ReplaySetup::of(&setup, None).play(false);
        same("film", &wet, &film);
        assert_eq!(wet.log, film.log);
    }
}

#[test]
fn a_lightning_delay_rests_everyone_and_the_game_goes_on() {
    let level = Level::NFL;
    let (mut late, mut plays) = (0.0, 0.0);
    for seed in 20..26u64 {
        let (home, away) = teams(level, seed as u32, 0.55, 0.5);
        let mut setup = GameSetup::new(&home, &away, level, seed);
        let whole = play_game(&setup);
        setup.sky = sky(&[Turn { hold: 95, ..rain(0.65) }]);
        let held = play_game(&setup);
        let note = held.stats.skies[0];
        assert_eq!((note.hold, held.stats.delay(), held.stats.finish()), (95, 95, Finish::SameDay));
        assert!(parts(&whole, &held) >= note.from);
        assert!(held.log.iter().any(|l| l.2.contains("Back after 95 minutes, in the rain.")), "{:?}", held.log);
        assert!(held.stats.plays.iter().any(|p| p.quarter >= 4), "the rest is played");
        late += note.from as f64;
        plays += held.stats.plays.len() as f64;
    }
    assert!((0.55..0.75).contains(&(late / plays)), "stopped {:.2} of the way", late / plays);
}

#[test]
fn a_game_that_cant_finish_tonight_goes_on_tomorrow_or_ends_there() {
    let level = Level::HS;
    let (mut called, mut next) = (0, 0);
    for seed in 40..52u64 {
        let (home, away) = teams(level, seed as u32, 0.75, 0.35);
        let mut setup = GameSetup::new(&home, &away, level, seed);
        setup.sky = sky(&[Turn { hold: 140, resume: Resume::Tomorrow, ..rain(0.8) }]);
        let r = play_game(&setup);
        let last = r.stats.plays.last().unwrap();
        match r.stats.finish() {
            Finish::Called => {
                called += 1;
                let (q, clock) = r.stats.skies[0].called.unwrap();
                assert_eq!(q, 4);
                assert!(clock > 100.0 && last.n < r.stats.skies[0].from);
                assert!((r.stats.score[0] - r.stats.score[1]).abs() >= 10, "{:?}", r.stats.score);
                // A playoff game is always finished.
                setup.playoff = true;
                assert_eq!(play_game(&setup).stats.finish(), Finish::NextDay);
            }
            Finish::NextDay => {
                next += 1;
                assert!(last.n >= r.stats.skies[0].from && last.quarter >= 4);
            }
            Finish::SameDay | Finish::NoContest => panic!("held past the night"),
        }
    }
    println!("called {called}, next day {next}");
    assert!(called > 0 && next > 0, "called {called}, next day {next}");
}

#[test]
fn nobody_comes_back_so_the_score_stands_or_it_never_counted() {
    let level = Level::FBS;
    let (mut stands, mut void) = (0, 0);
    for seed in 60..66u64 {
        let (home, away) = teams(level, seed as u32, 0.7, 0.4);
        let mut setup = GameSetup::new(&home, &away, level, seed);
        // Before halftime it is a no contest whoever leads.
        setup.sky = sky(&[Turn { hold: 150, resume: Resume::Never, ..rain(0.3) }]);
        let r = play_game(&setup);
        assert_eq!(r.stats.finish(), Finish::NoContest);
        assert!(r.stats.plays.iter().all(|p| p.quarter <= 2), "nothing is played after it");
        assert!(r.log.iter().any(|l| l.2.contains("it's a no contest")), "{:?}", r.log);
        // Past halftime the leader has won it.
        setup.sky = sky(&[Turn { hold: 150, resume: Resume::Never, ..rain(0.7) }]);
        let r = play_game(&setup);
        let level = r.stats.score[0] == r.stats.score[1];
        assert_eq!(r.stats.finish(), if level { Finish::NoContest } else { Finish::Called });
        *(if level { &mut void } else { &mut stands }) += 1;
    }
    assert!(stands > void, "{stands} stand, {void} level");
}

#[test]
fn the_field_stays_wet_after_the_rain() {
    let dry_sky = |at: f64| Turn { at, temperature: 52.0, wind: 14.0, wind_along: -0.6, ..Turn::default() };
    for turf in [false, true] {
        let (home, away) = teams(Level::NFL, 9, 0.55, 0.5);
        let mut setup = GameSetup::new(&home, &away, Level::NFL, 9);
        setup.cond.turf = turf;
        setup.sky = sky(&[rain(0.2), dry_sky(0.5)]);
        let r = play_game(&setup);
        let [rained, stopped] = [r.stats.skies[0], r.stats.skies[1]];
        assert!(rained.rain && rained.soaked == 0.0, "the rain itself is the wet ball");
        assert!(!stopped.rain && stopped.soaked > 0.0, "{stopped:?}");
        assert!(
            r.log.iter().any(|l| l.2.starts_with("The rain stops.") && l.2.contains("still wet") != turf),
            "{:?}",
            r.log
        );
        // Grass holds more of it than turf.
        assert_eq!(stopped.soaked < 0.5, turf);
        // The next day it is dry again.
        setup.sky = sky(&[rain(0.2), Turn { hold: 150, resume: Resume::Tomorrow, ..dry_sky(0.4) }]);
        let r = play_game(&setup);
        assert_eq!(r.stats.finish(), Finish::NextDay);
        assert_eq!(r.stats.skies[1].soaked, 0.0);
    }
}

#[test]
fn your_live_game_sleeps_until_its_other_day() {
    let level = Level::FBS;
    let (home, away) = teams(level, 71, 0.55, 0.5);
    let mut setup = GameSetup::new(&home, &away, level, 71);
    setup.sky = sky(&[Turn { hold: 150, resume: Resume::Tomorrow, ..rain(0.3) }]);
    let whole = play_game(&setup);
    assert_eq!(whole.stats.finish(), Finish::NextDay);
    // Whatever stops for you, the night does.
    for stop in [StopMode::Off, StopMode::Situations] {
        let settings = Settings { stop, ..Settings::default() };
        let mut live = LiveGame::new(home.clone(), away.clone(), Params::of(&setup), 0, settings);
        live.to_the_night();
        let step = live.run();
        assert_eq!(step.pending.unwrap().ask, Ask::Overnight);
        let last = step.result.stats.plays.last().unwrap().n;
        assert!(last < whole.stats.skies[0].from, "nothing of the next day shows: {last}");
        // Saved overnight and loaded, it waits at the same place: a save
        // keeps the answers and where the staff had it to, not the stop.
        let ctl = serde_json::to_string(&live.ctl).unwrap();
        live.ctl = serde_json::from_str(&ctl).unwrap();
        assert!(live.ctl.pending.is_none());
        assert_eq!(live.run().pending.unwrap().ask, Ask::Overnight);
        // The books and the film read the whole game.
        same("the books", &whole, &live.clone().finish());
        live.answer(Input::Resume);
        same("the rest", &whole, &live.finish());
    }
}

#[test]
fn ending_it_early_is_yours_to_say() {
    let level = Level::HS;
    let (mut ended, mut finished) = (0, 0);
    for seed in 40..52u64 {
        let (home, away) = teams(level, seed as u32, 0.75, 0.35);
        let mut setup = GameSetup::new(&home, &away, level, seed);
        setup.sky = sky(&[Turn { hold: 140, resume: Resume::Tomorrow, ..rain(0.8) }]);
        let alone = play_game(&setup).stats.finish();
        let mut live = LiveGame::new(home.clone(), away.clone(), Params::of(&setup), 0, Settings::default());
        // Answer with the staff up to the lightning.
        let mut step = live.run();
        for _ in 0..200 {
            match &step.pending {
                Some(p) if !matches!(p.ask, Ask::EndEarly | Ask::Overnight) => step = live.answer(Input::Staff),
                _ => break,
            }
        }
        let p = step.pending.expect("the night stops it");
        if p.ask != Ask::EndEarly {
            assert_eq!(alone, Finish::NextDay, "a close game you lead goes on tomorrow");
            continue;
        }
        assert_eq!(p.staff_end, alone == Finish::Called);
        assert_eq!(live.clone().answer(Input::EndEarly(true)).pending.map(|p| p.ask), None);
        ended += 1;
        assert_eq!(live.answer(Input::EndEarly(false)).pending.unwrap().ask, Ask::Overnight);
        assert_eq!(live.finish().stats.finish(), Finish::NextDay);
        finished += 1;
    }
    assert!(ended > 0 && finished == ended, "asked {ended}");
}
