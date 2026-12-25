//! The league pays the players for the playoffs (`pro::playoff_pay`): the
//! real amounts, who qualifies at each round, whose books it goes on, and
//! the seasons behind in a file from before.

use crate::world::nfl_year::{NflTeamSeason, new_season};
use crate::world::pro::playoff_pay::{self, Pays, amount};
use crate::world::pro::{ProSeason, Status, money, pay};
use crate::world::{World, WorldOptions};

/// A season with its playoff field set: two clubs of one conference and
/// one of the other, their men with a clean row each.
fn world() -> (World, [usize; 3]) {
    // An empty world stands twelve years before its start: 2026.
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2038, ..Default::default() });
    let mut s = new_season(&w);
    let full: Vec<usize> = (0..w.clubs.len()).filter(|&t| w.clubs[t].roster.len() > 20 && s.active[t]).collect();
    let a = full[0];
    let b = *full.iter().find(|&&t| t != a && s.conf[t] == s.conf[a]).unwrap();
    let x = *full.iter().find(|&&t| s.conf[t] != s.conf[a]).unwrap();
    // The first won its division, the second is a wild card.
    (s.seed[a], s.seed[b], s.seed[x]) = (Some(2), Some(7), Some(1));
    s.started = true;
    s.booked = true;
    w.nfl_season = Some(s);
    let year = w.year;
    assert_eq!(year, 2026);
    for t in [a, b, x] {
        w.clubs[t].cash.clear();
        w.clubs[t].listed.clear();
        for i in w.clubs[t].roster.clone() {
            let c = w.people[i].pro.as_mut().unwrap();
            c.status = Status::Roster;
            c.seasons.clear();
            c.other.clear();
            (c.earnings, c.early, c.suspended, c.exempt) = (0.0, None, 0, 0);
            c.credited = 5;
            c.season_mut(year);
        }
    }
    (w, [a, b, x])
}

fn paid(w: &World, i: usize) -> f64 {
    let c = w.people[i].pro.as_ref().unwrap();
    let row = c.seasons.iter().find(|s| s.year == w.year).unwrap();
    assert_eq!(c.earnings, row.pay, "his career and his season move together");
    row.pay
}

fn cash(w: &World, t: usize) -> f64 {
    w.clubs[t].cash.iter().map(|x| x.1).sum()
}

fn on_for(w: &mut World, t: usize, i: usize, games: u8) {
    let id = w.people[i].player.id;
    w.clubs[t].listed.retain(|x| x.0 != id);
    w.clubs[t].listed.push((id, games));
}

#[test]
fn each_round_pays_the_agreements_amount() {
    // A division winner that wins it all from wild card weekend.
    let run = |y: i32| {
        [Pays::WildCard(true), Pays::Divisional, Pays::Conference, Pays::SuperBowl(true)]
            .iter()
            .map(|&p| amount(y, p))
            .sum::<f64>()
    };
    assert_eq!(run(2026), 404_000.0);
    assert_eq!(run(2014), 189_000.0);
    assert_eq!(amount(2026, Pays::Bye), 59_500.0);
    assert_eq!(amount(2019, Pays::Bye), 0.0);
    // The Super Bowl of January 1998 closed the 1997 season.
    assert_eq!((amount(1997, Pays::SuperBowl(true)), amount(1997, Pays::SuperBowl(false))), (48_000.0, 29_000.0));
    for y in 1967..2050 {
        for p in [Pays::WildCard(true), Pays::WildCard(false), Pays::Divisional, Pays::Conference] {
            assert!(amount(y, p) > 0.0 && amount(y, p) >= amount(y - 1, p), "{y} {p:?}");
            assert!(amount(y, p) < amount(y, Pays::SuperBowl(true)));
        }
    }
}

#[test]
fn a_wild_card_game_pays_the_list_and_the_injured_the_same() {
    let (mut w, [a, b, _]) = world();
    let year = w.year;
    let r = w.clubs[a].roster.clone();
    w.people[r[1]].pro.as_mut().unwrap().status = Status::Reserve;
    w.people[r[2]].pro.as_mut().unwrap().suspended = 2;
    for &i in &r[3..5] {
        let c = w.people[i].pro.as_mut().unwrap();
        c.status = Status::PracticeSquad;
        c.contract = Some(money::build(a, money::Kind::PracticeSquad, year, &money::Terms::flat(1, 247_500.0)));
    }
    let away = w.clubs[b].roster[0];
    playoff_pay::game(&mut w, 1, [a, b], true, &[r[4]]);
    assert_eq!(paid(&w, r[0]), 64_500.0);
    assert_eq!(paid(&w, r[1]), 64_500.0);
    assert_eq!(paid(&w, r[2]), 0.0);
    // The squad: a week of its own pay, or the game's for the man called up.
    let week = 247_500.0 / w.dates.nfl_weeks.len() as f64;
    assert!((paid(&w, r[3]) - week).abs() < 0.01);
    assert_eq!(paid(&w, r[4]), 64_500.0);
    // The other club was a wild card.
    assert_eq!(paid(&w, away), 59_500.0);
    // The league's money is on no club's cash; the squad's week is.
    assert!((cash(&w, a) - week).abs() < 0.01);
    assert_eq!(cash(&w, b), 0.0);
    let row = |i: usize| w.people[i].pro.as_ref().unwrap().seasons[0].postseason;
    assert_eq!((row(r[0]), row(r[3])), (64_500.0, 0.0));
    // It was a game on the list for the 53 and the man called up.
    let id = |i: usize| w.people[i].player.id;
    assert_eq!([r[0], r[1], r[2], r[3], r[4]].map(|i| w.clubs[a].games_listed(id(i))), [1, 0, 0, 0, 1]);
}

#[test]
fn the_last_two_rounds_read_the_games_on_the_list() {
    let (mut w, [a, b, x]) = world();
    let r = w.clubs[a].roster.clone();
    let other = w.clubs[x].roster[0];
    for (k, games) in [17, 2, 17, 0, 0, 9, 4, 9, 2].into_iter().enumerate() {
        on_for(&mut w, a, r[k], games);
    }
    // Hurt in the season; hurt in camp, a veteran and a rookie.
    for &i in &r[2..5] {
        w.people[i].pro.as_mut().unwrap().status = Status::Reserve;
    }
    w.people[r[4]].pro.as_mut().unwrap().credited = 0;
    // Let go since: after nine games, four, nine but a rival's now, two.
    for (k, team) in [(5, None), (6, None), (7, Some(b)), (8, None)] {
        let i = r[k];
        w.clubs[a].roster.retain(|&j| j != i);
        let c = w.people[i].pro.as_mut().unwrap();
        c.team = team;
        c.status = if team.is_some() { Status::Roster } else { Status::FreeAgent };
    }
    playoff_pay::game(&mut w, 3, [a, b], true, &[]);
    let whole = 87_000.0;
    let got: Vec<f64> = r[..9].iter().map(|&i| paid(&w, i) / whole).collect();
    assert_eq!(got, [1.0, 0.5, 1.0, 0.5, 0.0, 1.0, 0.5, 0.0, 0.0]);
    // Against the other conference's club, which has a man of theirs now:
    // paid once, the better share.
    let i = r[5];
    let c = w.people[i].pro.as_mut().unwrap();
    (c.team, c.status) = (Some(x), Status::Roster);
    w.clubs[x].roster.push(i);
    on_for(&mut w, x, other, 17);
    on_for(&mut w, x, i, 5);
    let before = paid(&w, i);
    playoff_pay::game(&mut w, 4, [a, x], false, &[]);
    assert_eq!(paid(&w, other), 188_000.0);
    assert_eq!(paid(&w, i) - before, 188_000.0);
    assert_eq!(paid(&w, r[0]), whole + 113_000.0);
    assert!(pay::parted(&w).is_empty());
}

#[test]
fn a_file_from_before_pays_the_winters_behind_once() {
    let (mut w, [a, b, _]) = world();
    let old = w.year - 1;
    let r = w.clubs[a].roster.clone();
    let season = |t: usize, round: u32| NflTeamSeason {
        year: old,
        team: t,
        wins: 12,
        losses: 5,
        ties: 0,
        coach: None,
        round,
        division_title: t == a,
        sides: None,
    };
    w.nfl_seasons = vec![season(a, 5), season(b, 0)];
    w.nfl_season.as_mut().unwrap().started = false;
    let line = |games: u32| Some(Box::new(crate::game::stats::StatLine { games, ..Default::default() }));
    let row = |team: usize, weeks: u32, games: u32| ProSeason {
        year: old,
        team: Some(team),
        games: weeks,
        full_pay_weeks: weeks,
        pay: 1.0e6,
        playoffs: line(games).filter(|_| games > 0),
        ..Default::default()
    };
    // A regular on the champions, who rested wild card weekend; one let go
    // after four games; and a man on a club that stayed home.
    let men = [(r[0], row(a, 17, 3)), (r[1], row(a, 4, 0)), (r[2], row(b, 17, 0))];
    for (i, s) in men {
        let c = w.people[i].pro.as_mut().unwrap();
        c.seasons = vec![s];
        c.earnings = 1.0e6;
    }
    let earned = |w: &World| [0, 1, 2].map(|k| w.people[r[k]].pro.as_ref().unwrap().earnings - 1.0e6);
    let want = [53_500.0 + 58_500.0 + 81_000.0 + 178_000.0, 0.5 * (81_000.0 + 178_000.0), 0.0];
    playoff_pay::after_load(&mut w);
    assert_eq!(earned(&w), want);
    playoff_pay::after_load(&mut w);
    assert_eq!(earned(&w), want);
    assert!(pay::parted(&w).is_empty());
}
