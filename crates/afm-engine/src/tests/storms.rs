//! Severe weather and the games it moves (`world::storms`), and games
//! lightning stops for the night, whose result is filed the day they end.
//! The weather is the world's seed's, so each test looks for a seed whose
//! storm or lightning reaches the game it needs.

use crate::calendar::weather::Severe;
use crate::calendar::{Date, Kind, Moment, Weekday};
use crate::game::stats::Finish;
use crate::world::storms::{self, at_club, at_college};
use crate::world::{World, college, franchise, hs_year, nfl_year, schedule, season};

/// Seeds to look through: reading a day's weather costs next to nothing.
const SEEDS: u32 = 4000;

/// A tiny world's NFL with its schedule made and its season on.
fn nfl() -> World {
    let mut w = super::legacy::seat("nfl");
    w.nfl_season = Some(nfl_year::new_season(&w));
    let release = w.dates.schedule_release;
    nfl_year::build_schedule(&mut w, release);
    w.nfl_season.as_mut().unwrap().started = true;
    w
}

/// Every NFL game: its week, clubs and kickoff.
fn slate(w: &World) -> Vec<(usize, (usize, usize), Moment)> {
    let s = w.nfl_season.as_ref().unwrap();
    (0..s.weeks.len()).flat_map(|k| s.weeks[k].iter().zip(&s.slots[k]).map(move |(&g, x)| (k, g, x.at))).collect()
}

#[test]
fn a_blizzard_or_a_landfall_moves_nfl_games_and_calls_none_off() {
    let mut w = nfl();
    let open = |w: &World, h: usize| crate::world::finance::nfl::roof(w, h, w.year) == franchise::Roof::Open;
    let (weeks, slots, byes) = {
        let s = w.nfl_season.as_ref().unwrap();
        (s.weeks.clone(), s.slots.clone(), s.byes.clone())
    };
    let games = slate(&w).len();
    // A game abroad is played in its own town's weather.
    let abroad = |k: usize, pair: (usize, usize)| {
        let g = weeks[k].iter().position(|x| *x == pair).unwrap();
        slots[k][g].site.is_some()
    };
    let before: Vec<_> = slate(&w).into_iter().filter(|x| !abroad(x.0, x.1)).collect();
    let (mut day, mut roof, mut later) = (0, 0, 0);
    // A snow game in the north in December and one on the Gulf in September.
    for why in [Severe::Blizzard, Severe::Hurricane] {
        for seed in 0..SEEDS {
            if (day > 3 && roof > 3 && why == Severe::Blizzard) || (later > 0 && why == Severe::Hurricane) {
                break;
            }
            w.options.seed = seed;
            let hit = before.iter().find(|&&(k, (h, _), at)| {
                (if why == Severe::Blizzard { (11..17).contains(&k) && open(&w, h) } else { k < 8 })
                    && at_club(&w, h, at) == Some(why)
            });
            let Some(&(k, pair, at)) = hit else { continue };
            storms::nfl(&mut w, at.date.add(-2));
            let now = slate(&w);
            assert_eq!(now.len(), games, "no NFL game is called off");
            let &(k2, _, at2) = now.iter().find(|x| x.1 == pair && x.2.date >= at.date).unwrap();
            let s = w.nfl_season.as_ref().unwrap();
            let i = s.weeks[k2].iter().position(|x| *x == pair).unwrap();
            let slot = &s.slots[k2][i];
            let storm = slot
                .storm
                .unwrap_or_else(|| panic!("{why:?} in week {k}, {pair:?} at {at:?}, seed {seed}: nowhere to go"));
            assert_eq!((storm.from, storm.why), (at.date, why));
            if let Some(town) = &slot.site {
                roof += 1;
                assert_eq!((k2, at2), (k, at), "the same kickoff under a roof");
                assert_ne!(*town, crate::world::finance::nfl::city(&w, pair.0, w.year).0);
            } else {
                assert_eq!(at_club(&w, pair.0, at2), None, "clear where it went");
                for (_, g, o) in now.iter().filter(|x| x.1 != pair || x.2 != at2) {
                    if [g.0, g.1].iter().any(|t| *t == pair.0 || *t == pair.1) {
                        assert!(o.date.days_to(at2.date).abs() >= 4, "{o:?} and {at2:?}");
                    }
                }
                if k2 == k {
                    day += 1;
                    assert!((1..=2).contains(&at.date.days_to(at2.date)));
                } else {
                    later += 1;
                    assert_eq!(why, Severe::Hurricane);
                    assert!(k2 > k);
                    assert_eq!([pair.0, pair.1].map(|t| s.byes[t]), [Some(w.dates.nfl_weeks[k]); 2]);
                }
            }
            // The next morning it stays where it went.
            let again = slate(&w);
            storms::nfl(&mut w, at.date.add(-1));
            assert!(slate(&w).contains(again.iter().find(|x| x.1 == pair && x.2 == at2).unwrap()));
            let s = w.nfl_season.as_mut().unwrap();
            (s.weeks, s.slots, s.byes) = (weeks.clone(), slots.clone(), byes.clone());
        }
    }
    println!("{day} a day or two later, {roof} under a roof, {later} to a common bye");
    assert!(day > 0 && roof > 0 && later > 0, "{day} {roof} {later}");
}

/// A tiny world's college season, its FBS teams dressed.
fn college_year() -> World {
    let mut w = super::legacy::seat("college");
    let mut cs = college::new_season(&w);
    cs.teams = w.programs.iter().map(|p| season::game_team(&w, p)).collect();
    cs.coaches = w.programs.iter().map(|p| season::coach_context(&w, p)).collect();
    cs.men = college::division_men(&w, &cs.teams);
    (cs.started, cs.on_engine) = (true, true);
    w.college = Some(cs);
    w
}

#[test]
fn a_storm_moves_a_college_game_or_makes_it_a_no_contest() {
    let mut w = college_year();
    let games = w.college.as_ref().unwrap().games.clone();
    let (mut moved, mut early, mut off) = (0, 0, 0);
    for seed in 0..SEEDS {
        if moved > 40 && early > 3 && off > 3 {
            break;
        }
        w.options.seed = seed;
        let hit = games.iter().find_map(|g| Some((g.date, at_college(&w, g, g.date)?)));
        let Some((date, _)) = hit else { continue };
        for d in [-3, -2] {
            storms::college(&mut w, date.add(d));
        }
        let cs = w.college.as_ref().unwrap();
        assert_eq!(cs.games.len(), games.len());
        for (now, was) in cs.games.iter().zip(&games).filter(|(now, _)| now.storm.is_some()) {
            assert_eq!(now.storm.unwrap().from, was.date);
            if now.played.is_some_and(|p| p.cancelled) {
                off += 1;
                continue;
            }
            assert_ne!(now.date, was.date);
            assert_eq!(at_college(&w, now, now.date), None);
            assert!(now.date <= schedule::regular_end(now.division, &w.dates));
            for o in cs.games.iter().filter(|o| !std::ptr::eq(*o, now) && !o.played.is_some_and(|p| p.cancelled)) {
                if o.involves(now.home) || o.involves(now.away) {
                    assert!(o.date.days_to(now.date).abs() >= 5, "{:?} beside {:?}", o.date, now.date);
                }
            }
            moved += 1;
            early += (now.date < was.date) as u32;
        }
        w.college.as_mut().unwrap().games = games.clone();
    }
    println!("{moved} moved, {early} of them earlier, {off} called off");
    assert!(moved > off && early > 0 && off > 0, "{moved} {early} {off}");
}

/// Plays a day's college games.
fn play(w: &mut World, d: Date) {
    w.today = d;
    for t in college::final_whistles(w, d) {
        college::play_at(w, d, t);
    }
}

#[test]
fn a_college_game_stopped_for_the_night_counts_the_day_it_ends() {
    let mut w = college_year();
    let me = w.seat_college().unwrap();
    let games = w.college.as_ref().unwrap().games.clone();
    let ours: Vec<usize> = (0..games.len())
        .filter(|&k| games[k].involves(me) && games[k].date < w.dates.thanksgiving)
        .filter(|&k| [games[k].home, games[k].away].iter().all(|&t| w.college.as_ref().unwrap().teams[t].is_some()))
        .collect();
    let (mut next_day, mut void) = (0, 0);
    for seed in 0..SEEDS {
        if next_day > 0 && void > 0 {
            break;
        }
        w.options.seed = seed;
        for &k in &ours {
            let g = games[k].clone();
            w.today = g.date;
            let Some(s) = college::seat_setup(&w, me).filter(|s| s.params.sky.suspended()) else { continue };
            let mut live = crate::game::live::LiveGame::new(s.home, s.away, s.params, 0, Default::default());
            let whole = live.finish();
            let finish = whole.stats.finish();
            if !matches!(finish, Finish::NextDay | Finish::NoContest) || finish == Finish::NextDay && next_day > 0 {
                continue;
            }
            // Only this game is played, so the test stays quick.
            for (j, o) in w.college.as_mut().unwrap().games.iter_mut().enumerate() {
                if j != k && (o.date == g.date || o.date == g.date.add(1)) {
                    o.played = Some(schedule::Played { cancelled: true, ..Default::default() });
                }
            }
            let wins = |w: &World| {
                let r = &w.college.as_ref().unwrap().results;
                [g.home, g.away].map(|t| r[t].wins + r[t].losses)
            };
            let was = wins(&w);
            play(&mut w, g.date);
            let now = w.college.as_ref().unwrap().games[k].clone();
            match finish {
                Finish::NextDay => {
                    next_day += 1;
                    assert!(now.played.is_none(), "no result the first night");
                    assert_eq!((now.date, now.begun), (g.date.add(1), Some((g.date, g.kickoff))));
                    assert_eq!(wins(&w), was);
                    let said = |w: &World| {
                        w.calendar
                            .events
                            .values()
                            .flatten()
                            .any(|e| e.kind == Kind::Weather && e.text.contains("The rest is played on"))
                    };
                    assert!(said(&w));
                    play(&mut w, now.date);
                    let now = w.college.as_ref().unwrap().games[k].clone();
                    let p = now.played.expect("filed the day it ends");
                    assert_eq!(p.score.map(|x| x as i64), whole.stats.score.map(|x| x as i64), "the same game went on");
                    assert_eq!((p.finish, now.date), (Finish::NextDay, g.date.add(1)));
                    assert_eq!(wins(&w), was.map(|n| n + 1));
                }
                Finish::NoContest => {
                    void += 1;
                    let p = now.played.unwrap();
                    assert!(p.cancelled && p.finish == Finish::NoContest);
                    assert_eq!((now.date, wins(&w)), (g.date, was), "it counts for nobody");
                }
                _ => {}
            }
            w.college.as_mut().unwrap().games = games.clone();
        }
    }
    println!("{next_day} finished the next day, {void} no contests");
    assert!(next_day > 0, "no game of theirs ran out of night");
}

/// A tiny world's high school season.
fn high_schools() -> World {
    let mut w = super::legacy::seat("hs");
    w.recording = true;
    w.hs_season = Some(hs_year::new_season(&w));
    w
}

#[test]
fn a_storm_moves_a_high_school_week_and_a_playoff_round() {
    let mut w = high_schools();
    let me = w.seat_school().unwrap();
    let states: Vec<_> = w.hs_season.as_ref().unwrap().states.clone();
    let (mut moved, mut off, mut rounds) = (0, 0, 0);
    // The first day of the season to the last final.
    let first = states.iter().flat_map(|s| s.weeks.first()).min().copied().unwrap();
    let last = states.iter().map(|s| s.finals).max().unwrap();
    for seed in 0..400 {
        if moved > 20 && off > 3 && rounds > 5 {
            break;
        }
        w.options.seed = seed;
        let mut d = first.add(-3);
        while d <= last {
            storms::high_schools(&mut w, d);
            d = d.add(1);
        }
        for (st, was) in w.hs_season.as_ref().unwrap().states.iter().zip(&states) {
            let days: Vec<Date> = st.weeks.iter().chain(&st.rounds).copied().collect();
            for x in &st.later {
                let from = st.weeks[x.week as usize];
                assert!(x.why.is_some() && x.begun.is_none());
                let Some(on) = x.on else {
                    off += 1;
                    continue;
                };
                moved += 1;
                assert_ne!(on.weekday(), Weekday::Sun);
                assert!(days.iter().filter(|&&c| c != from).all(|c| c.days_to(on).abs() >= 4), "{on:?}");
                assert_eq!(st.game_on(x.week as usize, x.home as usize, x.away as usize), Some(on));
            }
            for &(r, storm) in &st.moved {
                rounds += 1;
                assert_eq!(storm.from, was.rounds[r as usize]);
                assert_ne!(st.rounds[r as usize], storm.from);
            }
            assert!(st.rounds.is_sorted(), "the rounds stay in order");
            assert_eq!(st.finals, *st.rounds.last().unwrap_or(&st.finals));
        }
        w.hs_season.as_mut().unwrap().states = states.clone();
    }
    println!("{moved} games moved, {off} called off, {rounds} rounds moved for {me}");
    assert!(moved > off && off > 0 && rounds > 0, "{moved} {off} {rounds}");
}

#[test]
fn a_high_school_game_stopped_for_the_night_counts_the_day_it_ends() {
    let mut w = high_schools();
    let me = w.seat_school().unwrap();
    let s = w.high_schools[me].state;
    let st = w.hs_season.as_ref().unwrap().states[s].clone();
    let slate: Vec<(usize, usize, usize)> = (0..st.weeks.len())
        .flat_map(|k| w.hs_season.as_ref().unwrap().week_games(s, k).map(move |&(h, a)| (k, h, a)).collect::<Vec<_>>())
        .filter(|&(_, h, a)| h == me || a == me)
        .collect();
    assert!(!slate.is_empty());
    // Boys for the two schools of each game (the empty world has none).
    for age in 14..=17 {
        w.add_class_aged(age);
    }
    let boys: Vec<usize> =
        (0..w.people.len()).filter(|&i| w.people[i].stage == crate::world::Stage::HighSchool).collect();
    let mut found = false;
    'games: for &(k, h, a) in &slate {
        for t in [h, a] {
            // The season reads its rosters when it opens.
            w.hs_season.as_mut().unwrap().results[t].roster = 50;
        }
        for (n, &i) in boys.iter().take(100).enumerate() {
            let t = [h, a][n % 2];
            let old = w.people[i].hs;
            w.high_schools[old].roster.retain(|&x| x != i);
            w.people[i].hs = t;
            w.high_schools[t].roster.push(i);
        }
        for seed in 0..600 {
            w.options.seed = seed;
            w.today = st.weeks[k];
            let Some(x) = hs_year::seat_setup(&w, me).filter(|x| x.params.sky.suspended()) else { continue };
            let mut live = crate::game::live::LiveGame::new(x.home, x.away, x.params, 0, Default::default());
            let whole = live.finish();
            if whole.stats.finish() != Finish::NextDay {
                continue;
            }
            let played = |w: &World| {
                let r = &w.hs_season.as_ref().unwrap().results;
                [h, a].map(|t| r[t].wins + r[t].losses)
            };
            let was = played(&w);
            let day = |w: &mut World, d: Date| {
                w.today = d;
                let t = hs_year::state_final(w, s, d);
                hs_year::games_at(w, d, t);
            };
            day(&mut w, st.weeks[k]);
            let on = w.hs_season.as_ref().unwrap().states[s].game_on(k, h, a);
            if w.hs_season.as_ref().unwrap().states[s].begun(k, h, a).is_none() {
                panic!("stopped in its setup, not on the day");
            }
            assert_eq!(on, Some(st.weeks[k].add(1)));
            assert_eq!(played(&w), was, "no result the first night");
            day(&mut w, on.unwrap());
            assert_eq!(played(&w), was.map(|n| n + 1), "filed the day it ends");
            found = true;
            break 'games;
        }
    }
    assert!(found, "no game of theirs ran out of night");
}
