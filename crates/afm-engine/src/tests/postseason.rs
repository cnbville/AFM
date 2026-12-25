//! The postseason as one read (`world::postseason`): names, places and
//! dates, the bracket from the day it is set, a bye team's road, and the
//! parts of the game that read them (selection day's word, the season's
//! end, the review meeting, the résumé after the turn of the year).

use super::legacy::you;
use crate::calendar::{Date, Level, Moment, YearDates};
use crate::world::college::{self, Poll, PollKind};
use crate::world::data::Division;
use crate::world::folk::{Team, boss};
use crate::world::nfl_year::{NflSeason, PlayedRound};
use crate::world::postseason::{Slot, Stage, last_day};
use crate::world::schedule::{Game, GameKind, Played};
use crate::world::seat::{Job, SeatGame};
use crate::world::yours::{self, Weight};
use crate::world::{World, WorldOptions};

/// A career at an FBS school on selection day 2026 or later, the regular
/// season's records written in, the field and the bowls just picked.
fn picked(year: i32) -> World {
    let mut w = before_the_picks(year);
    college::selection_day(&mut w);
    w
}

/// The same morning, before the picks.
fn before_the_picks(year: i32) -> World {
    let mut w = World::empty(WorldOptions {
        scale: 0.001,
        history_years: 0,
        start_year: 2026 + crate::world::SPIN_UP_YEARS as i32,
        ..Default::default()
    });
    let fbs: Vec<usize> = w.programs.iter().filter(|p| p.division == Division::FBS).map(|p| p.id).collect();
    w.start_career(&you(), Job::College(fbs[0]), 7);
    // The polls rank only teams with men on them.
    for &t in &fbs {
        w.programs[t].roster = vec![0];
    }
    w.year = year;
    w.rules = w.changes.rules(year);
    w.dates = YearDates::new(year);
    let mut cs = college::new_season(&w);
    cs.games.clear();
    cs.started = true;
    for &t in &fbs {
        let k = (t * 7919 % 97) as u32;
        let r = &mut cs.results[t];
        r.conf_wins = 3 + k % 6;
        r.conf_losses = 8 - r.conf_wins;
        r.wins = r.conf_wins + 3;
        r.losses = 12 - r.wins;
    }
    w.college = Some(cs);
    w.today = w.dates.selection_day;
    w
}

fn seated(w: &mut World, t: usize) {
    w.seat.as_mut().unwrap().program = Some(t);
}

fn seed(w: &World, s: usize) -> usize {
    *w.college.as_ref().unwrap().brackets[0].seed.iter().find(|x| *x.1 == s).unwrap().0
}

/// Plays every pending game of the bracket that `t` isn't in, or all of
/// them: `t` wins or loses by `wins`, the home side wins the rest.
fn play(w: &mut World, t: usize, wins: bool, all: bool) {
    let cs = w.college.as_mut().unwrap();
    let pending = cs.brackets[0].pending.clone();
    let mut last = w.today;
    for k in pending {
        let g = &mut cs.games[k];
        let mine = g.involves(t);
        if !mine && !all || g.played.is_some() {
            continue;
        }
        let home_won = if mine { (g.home == t) == wins } else { true };
        let score = if home_won { [24, 17] } else { [17, 24] };
        g.played = Some(Played { score, home_won, ..Played::default() });
        last = last.max(g.date);
    }
    w.today = last.add(1);
    college::advance_brackets(w);
}

#[test]
fn a_bye_team_reads_its_road_from_selection_day() {
    let mut w = picked(2026);
    let (me, five, twelve) = (seed(&w, 4), seed(&w, 5), seed(&w, 12));
    seated(&mut w, me);
    let r = w.playoff_road(me).expect("a road");
    assert_eq!((r.seed, r.bye), (4, true));
    assert!(r.name.ends_with(" Bowl (CFP quarterfinal)") && r.place.is_some(), "{}: {:?}", r.name, r.ground());
    // It waits for 5 against 12, whose day it knows.
    let mut meets = r.meets.clone();
    meets.sort_unstable();
    let mut want = vec![five, twelve];
    want.sort_unstable();
    assert_eq!(meets, want);
    let first = w.college_fixtures(Some(five)).into_iter().find(|f| f.playoff()).unwrap();
    assert_eq!((first.name.as_deref(), first.neutral), (Some("CFP first round"), false));
    assert_eq!(r.known, Some(first.date));
    assert!(r.date > first.date);
    // Its season is on: no "winter offseason", no review yet, and it isn't
    // told it missed.
    assert!(w.college_season_open(me));
    let title = w.dates.title_game;
    assert_eq!(last_day(&w, me, 2026), Some(title));
    let review = boss::meeting_days(&w, Team::College(me), 2026).unwrap().2;
    assert!(review > title, "the review waits for the title game: {review:?}");
    let n = yours::selection_news(&w, me).expect("selection day's word");
    assert_eq!(n.weight, Weight::Stop);
    assert!(n.text.contains("No. 4 seed, with a bye"), "{}", n.text);
    let letter = n.letter.as_ref().unwrap().body.join(" ");
    assert!(letter.contains(&r.name) && letter.contains("We meet the winner of "), "{letter}");
    yours::tell(&mut w, n);
    assert!(yours::selection_news(&w, me).is_none(), "told once");

    // The round before is played: the game is set, named and placed.
    play(&mut w, me, true, true);
    assert!(w.playoff_road(me).is_none());
    let f = w.college_fixtures(Some(me)).into_iter().find(|f| f.playoff()).unwrap();
    assert_eq!((f.name.as_deref(), f.date), (Some(r.name.as_str()), r.date), "the round it was told");
    assert_eq!(f.place, r.place);
    assert_eq!(f.versus(f.home), "vs");
    assert_eq!(f.versus(f.away), "vs", "a neutral game is \"vs\" for both");
    assert!(f.setting(me).starts_with(&format!("in the {} at ", r.name)), "{}", f.setting(me));
}

#[test]
fn a_winner_waits_for_the_semifinal_and_a_loser_is_done() {
    let mut w = picked(2026);
    let me = seed(&w, 1);
    play(&mut w, me, true, true);
    // My quarterfinal is played, the others aren't: the semifinal is next.
    play(&mut w, me, true, false);
    let r = w.playoff_road(me).expect("the semifinal");
    assert!(r.name.ends_with("(CFP semifinal)"), "{}", r.name);
    assert!(!r.bye);
    assert!(w.college_season_open(me));
    play(&mut w, me, true, true);
    let semi = w.college_fixtures(Some(me)).into_iter().rfind(|f| f.playoff()).unwrap();
    assert_eq!(semi.name.as_deref(), Some(r.name.as_str()));
    let out = if semi.home == me { semi.away } else { semi.home };
    // The other side loses: nothing left for it, from that night.
    play(&mut w, me, true, false);
    assert!(w.playoff_road(out).is_none() && !w.college_season_open(out));
    assert_eq!(last_day(&w, out, 2026), Some(semi.date));
    let last = w.playoff_road(me).unwrap();
    assert!(last.name.to_lowercase().contains("national championship"), "{}", last.name);
}

#[test]
fn the_bracket_is_whole_from_the_day_it_is_set() {
    for (year, seeds, byes) in [(2026, 12, 4), (2027, 24, 8)] {
        let mut w = picked(year);
        let trees = w.playoff_trees(Division::FBS, false);
        let t = &trees[0];
        assert_eq!((trees.len(), t.seeds.len(), t.season), (1, seeds, year));
        let names: Vec<&str> = t.rounds.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names[names.len() - 3..], ["Quarterfinals", "Semifinals", "National championship"]);
        assert_eq!(names[0], "First round");
        assert_eq!(t.rounds[0].ties.iter().filter(|x| x.bye()).count(), byes);
        for (r, round) in t.rounds.iter().enumerate() {
            assert_eq!(round.ties.len(), 1 << (t.rounds.len() - 1 - r));
            for x in round.ties.iter().filter(|x| !x.bye()) {
                assert!(!x.name.is_empty() && x.date > w.today, "{}: {:?}", x.name, x.date);
                assert_eq!(x.home.is_some(), r == 0, "only the first round is set");
            }
        }
        // The top seeds can't meet before the final.
        let side = |s: usize| t.rounds[0].ties.iter().position(|x| x.sides.contains(&Slot::Team(seed(&w, s)))).unwrap();
        let half = t.rounds[0].ties.len() / 2;
        assert_ne!(side(1) < half, side(2) < half);
        // Played out, every game is where the bracket said it would be.
        let planned: Vec<(Date, String)> = t
            .rounds
            .iter()
            .flat_map(|r| r.ties.iter().filter(|x| !x.bye()).map(|x| (x.date, x.name.clone())))
            .collect();
        let one = seed(&w, 1);
        while w.college.as_ref().unwrap().brackets[0].champion.is_none() {
            play(&mut w, one, true, true);
        }
        let done = w.playoff_trees(Division::FBS, false).remove(0);
        assert_eq!(done.champion, Some(one));
        let played: Vec<(Date, String)> = done
            .rounds
            .iter()
            .flat_map(|r| r.ties.iter().filter(|x| !x.bye()).map(|x| (x.date, x.name.clone())))
            .collect();
        assert_eq!(planned, played);
        assert!(done.rounds.iter().flat_map(|r| &r.ties).all(|x| x.bye() || x.score.is_some() && x.won.is_some()));
    }
}

#[test]
fn titles_and_bowls_have_names_and_places() {
    let mut w = picked(2026);
    let sec: Vec<usize> =
        w.programs.iter().filter(|p| p.division == Division::FBS && p.conference == "SEC").map(|p| p.id).collect();
    let mut g = Game::new(w.dates.conference_championships, sec[0], sec[1], Division::FBS, GameKind::ConferenceTitle);
    g.site = Some(college::neutral_site(Some("SEC"), Division::FBS, 2026));
    w.college.as_mut().unwrap().games.push(g);
    let f = w.college_fixtures(Some(sec[1])).into_iter().find(|f| f.stage == Stage::ConferenceTitle).unwrap();
    assert_eq!(f.name.as_deref(), Some("SEC Championship Game"));
    assert_eq!(f.versus(sec[1]), "vs");
    assert!(f.setting(sec[1]).starts_with("in the SEC Championship Game at "), "{}", f.setting(sec[1]));
    assert_ne!(f.ground(sec[1]), "Home");
    // A bowl team hears its bowl; a team left out hears that.
    let bowl = w.college_fixtures(None).into_iter().find(|f| f.stage == Stage::Bowl).unwrap();
    seated(&mut w, bowl.home);
    let n = yours::selection_news(&w, bowl.home).unwrap();
    assert!(n.text.contains(&format!("we are in the {} against", bowl.name.as_deref().unwrap())), "{}", n.text);
    let cs = w.college.as_ref().unwrap();
    let out = w
        .programs
        .iter()
        .filter(|p| p.division == Division::FBS)
        .map(|p| p.id)
        .find(|&t| !cs.games.iter().any(|g| g.involves(t)) && !cs.brackets[0].seed.contains_key(&t))
        .unwrap();
    seated(&mut w, out);
    let n = yours::selection_news(&w, out).unwrap();
    assert!(n.text.contains("no bowl or playoff place"), "{}", n.text);
    assert!(!w.college_season_open(out));
}

#[test]
fn last_seasons_resume_reads_last_seasons_games_and_polls() {
    let mut w = picked(2026);
    let me = seed(&w, 1);
    seated(&mut w, me);
    let (good, bad) = (seed(&w, 2), seed(&w, 12));
    let day = Date::ymd(2026, 10, 10);
    let poll = |date, kind| Poll { date, kind, top: vec![me, good, bad], points: Vec::new(), firsts: Vec::new() };
    let committee = Date::ymd(2026, 11, 3);
    let cs = w.college.as_mut().unwrap();
    cs.polls = vec![poll(day.add(-6), PollKind::Ap), poll(committee, PollKind::Cfp)];
    // The team's games, none of them coached by you (a January hire).
    for (k, (opp, us)) in [(good, 30u32), (bad, 10)].into_iter().enumerate() {
        let mut g = Game::new(day.add(7 * k as i32), me, opp, Division::FBS, GameKind::Regular);
        g.played = Some(Played { score: [us, 20], home_won: us > 20, ..Played::default() });
        cs.games.push(g);
    }
    assert!(w.legacy.games.is_empty());
    let read = |w: &World| {
        let r = crate::world::legacy::college::resume(w, me);
        (r.season, r.quality_wins, r.bad_losses)
    };
    w.today = Date::ymd(2026, 12, 20);
    let before = read(&w);
    assert_eq!(before, (2026, 1, 0), "a win over a ranked team; a loss to one isn't bad");
    let ranks = |w: &World| crate::world::legacy::college::resume(w, me).ranks;
    assert_eq!(ranks(&w), [(committee, 1)], "No. 1 in the committee's ranking");
    // The year turns: the table is empty, the season's own is kept.
    let mut kept = w.college.take().unwrap();
    w.prev_polls = kept.polls.clone();
    college::keep_for_next_year(&mut kept);
    w.college_prev = Some(kept);
    w.year = 2027;
    w.dates = YearDates::new(2027);
    w.college = Some(college::new_season(&w));
    w.today = Date::ymd(2027, 2, 1);
    assert_eq!(read(&w), before);
    assert_eq!(ranks(&w), [(committee, 1)]);
    assert_eq!(w.playoff_trees(Division::FBS, true).len(), 1, "last season's bracket is kept");
}

#[test]
fn a_bowl_team_waits_until_the_picks_are_made() {
    let mut w = before_the_picks(2026);
    // A smaller division's playoff has been on for weeks.
    let small: Vec<usize> = w.programs.iter().filter(|p| p.division == Division::D2).map(|p| p.id).take(2).collect();
    w.college.as_mut().unwrap().bowl_teams.extend(&small);
    let cs = w.college.as_ref().unwrap();
    let fbs = |t: usize| w.programs[t].division == Division::FBS;
    let six = (0..w.programs.len()).filter(|&t| fbs(t) && cs.results[t].wins >= 6).collect::<Vec<_>>();
    assert!(!six.is_empty() && six.iter().all(|&t| w.awaiting_pick(t) && w.college_season_open(t)));
    college::selection_day(&mut w);
    assert!(six.iter().all(|&t| !w.awaiting_pick(t)));
}

#[test]
fn a_game_at_a_neutral_site_reads_neutral_for_both_sides() {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, ..Default::default() });
    let day = Date::ymd(2027, 2, 14);
    let at = Moment::at(day, 18, 30);
    let bowl = PlayedRound { round: 4, home: 0, away: 1, at, score: None, home_won: true };
    w.nfl_season = Some(NflSeason { year: 2026, playoffs: vec![bowl], ..Default::default() });
    let game = |level, teams, neutral| SeatGame {
        date: day,
        level,
        teams,
        names: ["Home".into(), "Away".into()],
        stats: Default::default(),
        replay: Vec::new(),
        marks: Vec::new(),
        gone: Vec::new(),
        spread: None,
        neutral,
        talks: Default::default(),
        whistle: None,
        mine: None,
        hurt: Vec::new(),
        rested: Vec::new(),
    };
    // The Super Bowl, read from the season even with no flag kept.
    let sb = game(Level::Nfl, [0, 1], false);
    for side in 0..2 {
        assert_eq!(w.game_setting(&sb, side), "in the Super Bowl at SoFi Stadium, Inglewood");
    }
    assert_eq!(w.game_line(&sb), "Away 0 vs Home 0");
    // A title game elsewhere, by the flag kept with it.
    let title = game(Level::HighSchool, [0, 1], true);
    assert_eq!(w.game_setting(&title, 1), "at a neutral site");
    let home = game(Level::HighSchool, [0, 1], false);
    assert_eq!((w.game_setting(&home, 0), w.game_setting(&home, 1)), ("at home".into(), "on the road".into()));
}

/// The bowls outside the playoff still to be played: place in `BOWLS`,
/// sides.
fn bowl_sides(w: &World) -> Vec<(usize, usize, usize)> {
    w.college
        .as_ref()
        .unwrap()
        .games
        .iter()
        .filter_map(|g| match g.kind {
            GameKind::Bowl(k) if g.played.is_none() => Some((k, g.home, g.away)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_bowl_wants_a_new_guest_and_a_new_game() {
    use crate::calendar::data::BOWLS;
    use crate::world::bowls::Visit;
    let first = bowl_sides(&picked(2026));
    let small: Vec<_> = first.iter().copied().filter(|x| !BOWLS[x.0].major).collect();
    assert!(small.len() > 20, "a full bowl season");
    // The same December again, every bowl having had these guests the last
    // two years.
    let mut w = before_the_picks(2026);
    let cs = w.college.as_mut().unwrap();
    for year in [2024, 2025] {
        cs.bowl_book.extend(small.iter().map(|&(k, a, b)| Visit { year, bowl: k as u8, teams: [a as u16, b as u16] }));
    }
    college::selection_day(&mut w);
    let now = bowl_sides(&w);
    let back = now.iter().filter(|x| !BOWLS[x.0].major).map(|&(k, a, b)| {
        let old = small.iter().find(|o| o.0 == k);
        [a, b].iter().filter(|t| old.is_some_and(|o| o.1 == **t || o.2 == **t)).count()
    });
    let back: usize = back.sum();
    assert!(back * 5 < small.len() * 2, "{back} of {} guests came a third year in a row", small.len() * 2);
    // Nobody plays twice, and no team below five wins plays.
    let mut all: Vec<usize> = now.iter().flat_map(|x| [x.1, x.2]).collect();
    let n = all.len();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), n, "one bowl a team");
    let r = &w.college.as_ref().unwrap().results;
    assert!(all.iter().all(|&t| r[t].wins >= 5));
}

#[test]
fn you_may_turn_your_bowl_down_until_tuesday() {
    use crate::world::bowls;
    let mut w = picked(2026);
    let (_, home, away) = *bowl_sides(&w).iter().find(|x| w.programs[x.1].power_four()).expect("a power team");
    seated(&mut w, home);
    let c = bowls::choice(&w, home).expect("your bowl is yours to turn down");
    assert_eq!(c.against, away);
    let sunday = w.today;
    w.today = bowls::answer_by(&w).add(1);
    assert!(bowls::choice(&w, home).is_none());
    assert!(bowls::turn_down(&mut w, home).is_err(), "the day has passed");
    w.today = sunday;

    let by = bowls::turn_down(&mut w, home).expect("a team takes the place");
    let sides = bowl_sides(&w);
    assert!(!sides.iter().any(|x| x.1 == home || x.2 == home), "you stay home");
    assert!(sides.iter().any(|x| (x.1 == by && x.2 == away) || (x.1 == away && x.2 == by)));
    assert!(bowls::choice(&w, home).is_none(), "asked once");
    let cs = w.college.as_ref().unwrap();
    assert!(!cs.bowl_teams.contains(&home) && cs.bowl_teams.contains(&by));
    assert_eq!(cs.turned_down.len(), 1);
    assert!(w.calendar.on(w.today).iter().any(|e| e.text.contains("turns down")), "it makes the news");
}

#[test]
fn schools_say_no_more_often_from_2025() {
    let mut w = picked(2027);
    w.seat = None;
    let cs = w.college.as_ref().unwrap();
    let (games, teams) = (cs.games.clone(), cs.bowl_teams.clone());
    let mut nos = |played_in: i32| -> usize {
        let mut n = 0;
        for seed in 0..12 {
            let cs = w.college.as_mut().unwrap();
            (cs.games, cs.bowl_teams, cs.year) = (games.clone(), teams.clone(), played_in);
            cs.turned_down.clear();
            w.options.seed = seed;
            crate::world::bowls::answers(&mut w);
            n += w.college.as_ref().unwrap().turned_down.len();
        }
        n
    };
    // Nobody here lost his coach and no roster is hurt: only the snubbed and
    // the odd tired room stay home.
    let now = nos(2027);
    assert!((1..=24).contains(&now), "{now} in twelve Decembers");
    assert_eq!(nos(2015), 0, "unheard of before 2020");
}

/// Your FBS team in a bowl, with six men read in round 6 who would sit out.
fn doubters() -> (World, usize, Vec<usize>) {
    use crate::world::{DraftRead, Stage as Life};
    let mut w = picked(2026);
    let (_, home, _) = *bowl_sides(&w).first().expect("a bowl");
    seated(&mut w, home);
    w.add_class_aged(17);
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Life::HighSchool).take(6).collect();
    for &i in &men {
        let p = &mut w.people[i];
        (p.stage, p.college, p.class_of, p.college_seasons) = (Life::College, Some(home), 2021, 9);
        (p.trust, p.mood) = (0.5, 0.0);
        p.cal.draft_read = Some(DraftRead { grade: 60.0, score: 0.0, round: 6, ..Default::default() });
        w.programs[home].roster.push(i);
    }
    let today = w.today;
    let game = w.college.as_ref().unwrap().games.iter().find(|g| g.played.is_none() && g.involves(home)).unwrap().date;
    crate::world::bowl_talk::ask(&mut w, men.iter().map(|&i| (i, today.add(1), game)).collect());
    (w, home, men)
}

#[test]
fn your_men_ask_before_they_skip_the_bowl() {
    use crate::world::bowl_talk;
    use crate::world::folk::persona::coming::{self, Come};
    let (mut w, home, men) = doubters();
    assert!(men.iter().all(|&i| !w.people[i].cal.opted_out), "nobody is out before his talk");
    // Three ask on Monday, three on Tuesday.
    w.today = w.today.add(1);
    let asks = |w: &World| coming::comes(w).iter().filter(|a| a.why == Come::Bowl && a.urgent).count();
    assert_eq!(asks(&w), 3);
    coming::day(&mut w);
    let meeting = |w: &World, i: usize| {
        let id = w.people[i].player.id as u64;
        w.folk.scenes.iter().any(|s| !s.done && s.his_ask && s.a == id && s.title.contains("wants to talk about the"))
    };
    assert_eq!(men.iter().filter(|&&i| meeting(&w, i)).count(), 3, "a meeting each");
    // Two you talked to and won over, the rest you never saw.
    let won = men[..].iter().copied().filter(|&i| meeting(&w, i)).take(2).collect::<Vec<_>>();
    let key = bowl_talk::window(&w, w.people[won[0]].player.id).expect("his decision").key;
    assert!(key.starts_with(bowl_talk::WINDOW));
    for &i in &won {
        let id = w.people[i].player.id;
        let (talked, _) = (w.folk.bonds.talked.insert(id, w.today), ());
        assert!(talked.is_none());
        w.people[i].trust = 1.0;
        w.people[i].mood = 1.0;
    }
    w.today = w.today.add(9);
    // The draw is his own: over many worlds most of those you won over play.
    let mut plays = 0;
    for seed in 0..40 {
        w.options.seed = seed;
        let doubts = w.college.as_ref().unwrap().bowl_doubts.clone();
        bowl_talk::day(&mut w);
        for &i in &men {
            let out = std::mem::take(&mut w.people[i].cal.opted_out);
            w.people[i].cal.opt_out_on = None;
            assert!(out || won.contains(&i), "a man you never saw sits out");
            plays += !out as usize;
        }
        let cs = w.college.as_mut().unwrap();
        assert!(cs.bowl_doubts.is_empty(), "each has answered");
        cs.bowl_doubts = doubts;
        cs.out.clear();
    }
    assert!((35..=68).contains(&plays), "{plays} of 80 play");
    // The bowl turned down: nothing to sit out.
    w.today = w.dates.selection_day.add(1);
    crate::world::bowls::turn_down(&mut w, home).expect("Monday still");
    assert!(w.college.as_ref().unwrap().bowl_doubts.is_empty());
}
