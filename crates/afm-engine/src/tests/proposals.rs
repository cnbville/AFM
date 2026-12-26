//! Your staff's proposals read the schedule and the man before they speak
//! (`folk::proposals`; Cain 2026-12-26, a trainer who wanted to rest a hurt
//! starter after the season): in the NFL, in college and in high school.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::game::sim::InjuryKind;
use crate::training::seat::{Healing, Note};
use crate::world::folk::persona::{Them, makeup, meetings};
use crate::world::folk::scene::{self, Kind, Who};
use crate::world::folk::{Team, proposals, staffing};
use crate::world::{Stage, World};
use crate::world::{college, hs_year, nfl_year, plans};

const LEVELS: [&str; 3] = ["nfl", "college", "hs"];

/// You as a head coach with this season's schedule drawn and no game
/// played, and the days your team plays.
fn season(level: &str) -> (World, Vec<Date>) {
    let mut w = seat(level);
    match level {
        "nfl" => {
            let mut s = nfl_year::new_season(&w);
            s.z = vec![0.0; w.nfl.len()];
            s.staff = s.z.clone();
            s.started = true;
            w.nfl_season = Some(s);
            let d = w.dates.schedule_release;
            nfl_year::build_schedule(&mut w, d);
        }
        "college" => w.college = Some(college::new_season(&w)),
        _ => {
            // The tiny world's state has too few schools for a season: the
            // one game drawn is played every week.
            let mut hs = hs_year::new_season(&w);
            let h = w.seat.and_then(|s| s.program).unwrap();
            let g = hs.groups.iter_mut().find(|g| g.schedule.iter().flatten().any(|x| x.0 == h || x.1 == h));
            let g = g.expect("a game");
            let game = *g.schedule.iter().flatten().find(|x| x.0 == h || x.1 == h).unwrap();
            for week in g.schedule.iter_mut() {
                *week = vec![game];
            }
            w.hs_season = Some(hs);
            // And too few boys for a varsity: yours come from everywhere.
            for age in [17, 16] {
                w.add_class_aged(age);
            }
            let boys: Vec<usize> =
                (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(90).collect();
            for i in boys {
                let from = w.people[i].hs;
                w.high_schools[from].roster.retain(|&x| x != i);
                w.high_schools[h].roster.push(i);
                w.people[i].hs = h;
            }
        }
    }
    let games: Vec<Date> = plans::upcoming(&w).iter().map(|n| n.date).collect();
    assert!(games.len() >= 9, "{level}: {games:?}");
    (w, games)
}

/// The Monday of a day's week.
fn monday(mut d: Date) -> Date {
    while d.weekday() != Weekday::Mon {
        d = d.add(-1);
    }
    d
}

/// The Monday before your fifth game.
fn fifth_week(w: &mut World, games: &[Date]) {
    w.today = monday(games[4].add(-2));
}

fn write_up(w: &mut World, id: u32) {
    w.training.notes.push(Note { date: w.today, id, dept: "trainers".into(), text: "His load is up.".into() });
}

/// One of today's starters, no specialist, and his id.
fn starter(w: &World) -> (usize, u32) {
    use crate::positions::Position as P;
    let first = proposals::starters(w);
    let id = first.iter().find(|x| x.0 == P::IOL || x.0 == P::LB).and_then(|x| x.1.first()).copied().unwrap();
    (w.people.iter().position(|p| p.player.id == id).unwrap(), id)
}

fn open_ones(w: &World) -> usize {
    w.folk.scenes.iter().filter(|s| s.kind == Kind::Proposal && !s.done).count()
}

#[test]
fn a_starter_is_rested_only_in_a_game_week_with_a_month_to_gain() {
    for level in LEVELS {
        let (mut w, games) = season(level);
        let last = *games.last().unwrap();
        // Every Monday from the summer to the next one.
        let (mut yes, mut d) = (0, monday(games[0].add(-60)));
        while d < last.add(200) {
            w.today = d;
            let next = games.iter().copied().find(|&g| g >= d);
            let week = next.is_some_and(|g| (2..=7).contains(&d.days_to(g)) && g.days_to(last) >= 28);
            assert_eq!(proposals::rest_game(&w).is_some(), week, "{level}: {d:?} before {next:?}");
            assert_eq!(proposals::start_game(&w).is_some(), next.is_some_and(|g| d.days_to(g) <= 30), "{level}: {d:?}");
            yes += usize::from(week);
            d = d.add(7);
        }
        assert!(yes >= 4, "{level}: {yes} weeks");
    }
}

#[test]
fn after_the_season_no_coach_or_trainer_brings_an_idea_for_a_game() {
    for level in LEVELS {
        let (mut w, games) = season(level);
        let (_, id) = starter(&w);
        let last = *games.last().unwrap();
        w.folk.scenes.clear();
        for k in 0..20 {
            let d = monday(last).add(7 + 7 * k);
            w.today = d;
            write_up(&mut w, id);
            staffing::day(&mut w, d);
        }
        assert_eq!(w.folk.scenes.iter().filter(|s| s.kind == Kind::Proposal).count(), 0, "{level}");
    }
}

#[test]
fn in_season_the_staff_still_brings_its_ideas() {
    for level in LEVELS {
        let (mut w, games) = season(level);
        let (_, id) = starter(&w);
        w.folk.scenes.clear();
        let mut d = monday(games[0].add(-14));
        while d < *games.last().unwrap() {
            w.today = d;
            // A high school's staff may hold no position coach, and nobody
            // there is 27: its trainer speaks for a load.
            if d.weekday() == Weekday::Mon {
                write_up(&mut w, id);
            }
            staffing::day(&mut w, d);
            d = d.add(1);
        }
        let n = w.folk.scenes.iter().filter(|s| s.kind == Kind::Proposal).count();
        assert!((1..=9).contains(&n), "{level}: {n} proposals");
    }
}

#[test]
fn the_trainer_asks_for_a_man_who_starts_and_can_play() {
    for level in LEVELS {
        let (mut w, games) = season(level);
        fifth_week(&mut w, &games);
        let team = Team::seat(&w).unwrap();
        let (i, id) = starter(&w);
        write_up(&mut w, id);
        let ask = |w: &World| proposals::to_rest(w, &team.roster(w)).map(|x| x.0);
        assert_eq!(ask(&w), Some(i), "{level}: his load is up");
        // Out hurt, he rests already.
        let until = w.today.add(40);
        if level == "nfl" {
            w.people[i].pro.as_mut().unwrap().out_weeks = 5;
        } else {
            w.training.others_hurt.insert(id, (until, Some(InjuryKind::Knee)));
        }
        assert_ne!(ask(&w), Some(i), "{level}: a hurt man");
    }
}

#[test]
fn a_part_still_healing_is_the_trainers_reason() {
    let (mut w, games) = season("college");
    fifth_week(&mut w, &games);
    let (i, id) = starter(&w);
    let from = w.today.add(-20);
    let heal = Healing { kind: InjuryKind::Hamstring, from, back: w.today.add(-2), again: false };
    w.training.healing.insert(id, heal);
    assert_eq!(proposals::why_rest(&w, i), Some(proposals::Why::Healing("hamstring strain")));
    w.today = w.today.add(60);
    assert_eq!(proposals::why_rest(&w, i), None, "sound again, and too young to wear");
}

/// A rest proposal about the week's game, on your list.
fn rest(w: &mut World, id: u32) -> u32 {
    let game = proposals::rest_game(w).expect("a game week");
    let mut s = scene::Scene::new(Kind::Proposal, w.today, "The trainer wants to rest him");
    s.stops = false;
    s.team = Team::seat(w);
    (s.b, s.c) = (id as u64, 2);
    proposals::about(&mut s, game);
    scene::add(w, s)
}

#[test]
fn an_idea_nobody_answered_goes_with_its_game() {
    for level in LEVELS {
        let (mut w, games) = season(level);
        fifth_week(&mut w, &games);
        let (_, id) = starter(&w);
        w.folk.scenes.clear();
        let n = rest(&mut w, id);
        w.today = games[4];
        proposals::lapse(&mut w);
        assert_eq!(open_ones(&w), 1, "{level}: still a question on the morning of the game");
        w.today = games[4].add(1);
        proposals::lapse(&mut w);
        let s = w.folk.scenes.iter().find(|s| s.id == n).unwrap();
        assert!(s.done && s.picks.is_empty() && s.outcome[0].contains("is past"), "{level}: {s:?}");
        // One an older save kept without its game goes once the season is over.
        fifth_week(&mut w, &games);
        let n = rest(&mut w, id);
        w.folk.scenes.iter_mut().find(|s| s.id == n).unwrap().f[0] = 0.0;
        w.today = games.last().unwrap().add(10);
        proposals::lapse(&mut w);
        assert_eq!(open_ones(&w), 0, "{level}");
    }
}

#[test]
fn a_hurt_man_ends_the_question() {
    let (mut w, games) = season("nfl");
    fifth_week(&mut w, &games);
    let (i, id) = starter(&w);
    w.folk.scenes.clear();
    let n = rest(&mut w, id);
    w.people[i].pro.as_mut().unwrap().out_weeks = 12;
    let s = scene::open(&mut w, n).unwrap();
    assert!(s.done && s.picks.is_empty() && s.lines[0].text.contains("can't play now"), "{:?}", s.lines);
}

#[test]
fn the_trainer_brings_his_own_idea() {
    for level in LEVELS {
        let (mut w, games) = season(level);
        fifth_week(&mut w, &games);
        let (_, id) = starter(&w);
        let n = rest(&mut w, id);
        let him = proposals::trainer(&w, w.folk.scenes.iter().find(|s| s.id == n).unwrap()).unwrap();
        let brief = w.folk.scenes.iter().find(|s| s.id == n).unwrap().clone();
        assert_eq!(scene::across(&w, &brief), vec![Who::Cast(him.r.token())], "{level}: before it opens");
        let s = scene::open(&mut w, n).unwrap();
        assert!(s.lines.iter().any(|l| l.by == 2 && l.name == him.name), "{level}: he speaks by name: {:?}", s.lines);
        let room = meetings::room(&w, &s).expect("a talk");
        let there: Vec<Them> = room.present.iter().map(|p| p.who).collect();
        assert_eq!(there, vec![Them::Cast(him.r, him.term)], "{level}: he is across, not the player");
        assert!(meetings::named(&w, &s).iter().any(|x| x.0 == Them::Player(id)), "{level}: the player it's about");
        // Never answered, he minds, not the first coach in the world.
        let coach = makeup::key(Them::Coach(0));
        let before = (w.folk.mine.trust_of(him.key()).unwrap_or(0.5), w.folk.mine.trust_of(coach));
        scene::hand(&mut w, n).unwrap();
        assert!(w.folk.mine.trust_of(him.key()).unwrap() < before.0, "{level}");
        assert_eq!(w.folk.mine.trust_of(coach), before.1, "{level}");
    }
}
