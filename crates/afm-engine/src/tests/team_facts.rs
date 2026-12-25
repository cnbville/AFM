//! What a team did, said the way coaches say it (talk arguments,
//! `docs/design/talk-arguments.md`, "Every true argument counts"): wins
//! without the losses, places in the conference and the country, sacks and
//! turnovers, one game's score and the polls. A true one is true, a
//! made-up one is false, and words the world can't settle are neither.

use super::legacy::seat;
use crate::calendar::Date;
use crate::world::World;
use crate::world::college::{self, Poll, PollKind};
use crate::world::data::Division;
use crate::world::folk::cast::{self, CastRef};
use crate::world::folk::claims::check::around;
use crate::world::folk::claims::{Stated, Truth};
use crate::world::folk::persona::office;
use crate::world::folk::scene::{Kind, Scene};
use crate::world::folk::{Team, facts};
use crate::world::program::ProgramSeason;
use crate::world::schedule::Played;
use crate::world::season_page::{self as sp, Held};
use crate::world::tally::{Level, squads};

/// What your boss finds when he checks it.
fn told(w: &World, kind: &str, v: &str) -> Truth {
    let team = Team::seat(w).unwrap();
    let him = office::cast_them(w, CastRef::new(team, cast::boss_role(team), 0));
    let s = Scene::new(Kind::Sitdown, w.today, "A talk");
    around::read(w, &s, him, &Stated { kind: kind.into(), value: v.into(), ..Default::default() }).truth
}

/// A college seat in January 2027, after a 10-3 season that followed 5-8
/// and 8-5: 13 games, 30 points a game for and 17 against, 32 sacks made
/// and 12 taken, 24 takeaways and 10 giveaways. Its defense is second of
/// eight in the country in points and its class eighth.
fn world() -> (World, usize) {
    let mut w = seat("college");
    let year = w.year;
    w.today = Date::ymd(year + 1, 1, 12);
    let Some(Team::College(p)) = Team::seat(&w) else { panic!("a college seat") };
    w.programs[p].seasons.retain(|s| s.year < year - 2);
    for (y, wins, losses) in [(year - 2, 8, 5), (year - 1, 5, 8), (year, 10, 3)] {
        w.programs[p].seasons.push(row(y, wins, losses));
    }
    w.tallies.season = year;
    let fbs: Vec<usize> =
        (0..w.programs.len()).filter(|&k| w.programs[k].division == Division::FBS && k != p).collect();
    let line = |team: usize, against: u32, sacks: f32| {
        let mut own = vec![0.0; squads::BOX.len()];
        let mut theirs = own.clone();
        let at = |name: &str| squads::BOX.iter().position(|&n| n == name).unwrap();
        (own[at("plays")], own[at("yards")], own[at("sacks")], own[at("turnovers")]) = (900.0, 5200.0, 12.0, 10.0);
        (theirs[at("yards")], theirs[at("sacks")], theirs[at("turnovers")]) = (4000.0 + against as f32, sacks, 24.0);
        squads::Season {
            level: 0,
            team: team as u32,
            games: 13,
            wins: 10,
            losses: 3,
            points_for: 390,
            points_against: against,
            boxes: [own, theirs],
            ..Default::default()
        }
    };
    let rows = [(p, 221, 32.0), (fbs[0], 200, 40.0)]
        .into_iter()
        .chain((1..7).map(|k| (fbs[k], 300 + 10 * k as u32, 20.0 + k as f32)));
    for (t, against, sacks) in rows {
        w.tallies.squads.seasons.insert(squads::key(Level::College, t as u32), line(t, against, sacks));
    }
    (w, p)
}

fn row(year: i32, wins: u32, losses: u32) -> ProgramSeason {
    ProgramSeason {
        year,
        wins,
        losses,
        conference_title: false,
        national_title: false,
        coach: None,
        strength: 0.0,
        totals: Default::default(),
        conference_won: None,
        conference: None,
        division: None,
        points: [0, 0],
        share: None,
        vacated: 0,
        post: Default::default(),
        sides: None,
        rooms: None,
    }
}

use Truth::{False as F, True as T, Unknown as U};

#[test]
fn wins_are_read_without_the_losses() {
    let (w, _) = world();
    assert_eq!(facts::record_now(&w, Team::seat(&w).unwrap()), (0, 0));
    for (v, want) in [
        ("10-3 last year", T),
        ("won ten games last year", T),
        ("ten wins last season", T),
        ("a ten-win season", T),
        ("nine wins last year", F),
        ("12 wins last year", F),
        ("at least nine wins last year", T),
        ("five wins to ten in one year", T),
        ("from four wins to ten in one year", F),
        ("ten wins last year, double the year before", T),
        ("five wins two years ago, ten wins last year", T),
        ("eight wins three years ago", T),
        ("five wins the year before, ten in 2026", T),
        ("six wins the year before, ten wins last year", F),
        ("won five in a row", U),
        ("won three games against ranked teams", U),
    ] {
        assert_eq!(told(&w, "record", v), want, "{v}");
    }
}

#[test]
fn places_sacks_and_turnovers_are_read() {
    let (w, _) = world();
    for (v, want) in [
        ("defense gave up 17 points a game last year", T),
        ("defense gave up 24 points a game last year", F),
        ("a top ten defense in the country", T),
        ("second in the country in scoring defense", T),
        ("led the country in scoring defense", F),
        ("the number one defense in the nation", F),
        ("our defense had 32 sacks last year", T),
        ("32 sacks", T),
        ("our defense had 45 sacks", F),
        ("second in the nation in sacks", T),
        ("led the nation in sacks", F),
        ("gave up only 12 sacks all year", T),
        ("gave up 30 sacks last season", F),
        ("forced 24 turnovers last season", T),
        ("forced 35 turnovers last season", F),
        ("turned it over only 10 times all season", T),
        ("plus 14 turnover margin", T),
        ("ten wins and gave up 17 a game", T),
        ("ten wins and gave up 30 a game", F),
        ("the best defense we've had", U),
    ] {
        assert_eq!(told(&w, "record", v), want, "{v}");
    }
}

#[test]
fn one_games_score_and_the_polls_are_read() {
    let (mut w, p) = world();
    let year = w.year;
    w.college = Some(college::new_season(&w));
    let foe = {
        let page = sp::page(&w, crate::calendar::Level::College, p, Held::This).unwrap();
        page.games[0].opp
    };
    let cs = w.college.as_mut().unwrap();
    assert_eq!(cs.year, year);
    for g in cs.games.iter_mut().filter(|g| [g.home, g.away].contains(&p)) {
        // You won the first 34-17 and lost every other 10-24.
        let first = [g.home, g.away].contains(&foe);
        let (us, them) = if first { (34, 17) } else { (10, 24) };
        let score = if g.home == p { [us, them] } else { [them, us] };
        g.played = Some(Played { score, home_won: score[0] > score[1], ..Default::default() });
    }
    let others: Vec<usize> = (0..w.programs.len()).filter(|&k| k != p).take(24).collect();
    let mut top = others.clone();
    top.insert(11, p);
    let cs = w.college.as_mut().unwrap();
    cs.polls.clear();
    cs.polls.push(Poll {
        date: Date::ymd(year, 11, 1),
        kind: PollKind::Ap,
        top,
        points: Vec::new(),
        firsts: Vec::new(),
    });
    let name = w.program_name(foe).to_string();
    let page = sp::page(&w, crate::calendar::Level::College, p, Held::This).unwrap();
    let never = (0..w.programs.len())
        .find(|&k| {
            k != p
                && w.programs[k].division == Division::FBS
                && page.games.iter().all(|g| g.opp != k)
                && !name.contains(w.program_name(k))
                && !w.program_name(k).contains(&name)
        })
        .unwrap();
    let never = w.program_name(never).to_string();
    for (v, want) in [
        (format!("beat {name} 34-17"), T),
        (format!("beat {name} 45-10"), F),
        (format!("beat {name} by 17"), T),
        (format!("lost to {name}"), F),
        (format!("put up 34 on {name}"), T),
        (format!("put up 52 on {name} this year"), F),
        (format!("beat {never} this season"), F),
        (format!("ten wins, beat {name} 34-17"), T),
        (format!("nine wins, beat {name} 34-17"), F),
        ("lost 24-10 last game".to_string(), T),
        ("ranked 12th".to_string(), T),
        ("a top 25 team".to_string(), T),
        ("a top ten team in the country".to_string(), F),
    ] {
        assert_eq!(told(&w, "record", &v), want, "{v}");
    }
}
