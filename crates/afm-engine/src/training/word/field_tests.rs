//! His word on special teams, on playing hurt and on reporting: each has
//! its effect where that decision is made, and whether he keeps it is him.

use super::field;
use super::tests::{makeup, weeks};
use super::*;
use crate::attributes::Attr;
use crate::game::flow::{kick_unit_with, starters_of};
use crate::game::roster::OffScheme;
use crate::game::sim::Injury;
use crate::game::synthetic::synthetic_team;
use crate::game::{GamePlayer, GameTeam};
use crate::player::Level;
use crate::positions::Position;
use crate::training::seat::Hurt;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::asks::Asks;
use crate::world::folk::persona::wants::Acting;
use crate::world::folk::talks::PromiseTo;

/// Your college program with one ordinary sophomore on it, in September.
fn one_man() -> (World, usize) {
    let (mut w, i) = super::tests::one_man();
    w.today = Date::ymd(w.dates.season, 9, 2);
    (w, i)
}

/// One game a week for his school from `first`, `n` of them.
fn schedule(w: &mut World, first: Date, n: i32) {
    use crate::world::schedule::{Game, GameKind};
    let p = w.seat.and_then(|s| s.program).unwrap();
    let o = (0..w.programs.len()).find(|&q| q != p).unwrap();
    let mut cs = crate::world::college::new_season(w);
    let one = cs.games[0].clone();
    cs.games = (0..n)
        .map(|k| Game {
            date: first.add(7 * k),
            home: p,
            away: o,
            division: w.programs[p].division,
            kind: GameKind::Regular,
            played: None,
            ..one.clone()
        })
        .collect();
    w.college = Some(cs);
}

/// The next Saturday from today.
fn saturday(w: &World) -> Date {
    (0..7).map(|k| w.today.add(k)).find(|d| d.weekday() == crate::calendar::Weekday::Sat).unwrap()
}

fn yes(w: &mut World, i: usize, ask: &Request) -> Vec<String> {
    let him = Them::Player(w.people[i].player.id);
    Asks.run(w, him, ask).done
}

/// A team whose first man of the kind asked is him, a starter.
fn team_with(w: &World, i: usize, pos: Position) -> (GameTeam, usize) {
    let mut t = synthetic_team("A", Level::FBS, 0.0, OffScheme::WideZone, 5);
    let at = *starters_of(&t).iter().find(|&&k| t.players[k].position == pos).unwrap();
    t.players[at].id = w.people[i].player.id;
    (t, at)
}

/// The same man on the same day in another season: nothing said, nobody
/// hurt.
fn fresh(w: &mut World, seed: u32, d: Date) {
    (w.options.seed, w.today) = (seed, d);
    w.training.words.clear();
    w.training.hurt.clear();
    w.training.healing.clear();
    w.folk.rushed.clear();
}

/// He is out with it from today for `days`, `gone` of them behind him.
fn hurts(w: &mut World, i: usize, kind: InjuryKind, days: i32, gone: i32) {
    let id = w.people[i].player.id;
    let from = w.today.add(-gone);
    w.training.hurt.retain(|h| h.id != id);
    w.training.hurt.push(Hurt { id, kind: Some(kind), from, until: from.add(days), how: "game".into() });
    w.training.healing.remove(&id);
    w.training.log_hurt(id, kind, days as u32, from);
}

#[test]
fn the_three_are_read_for_what_they_are() {
    let (w, i) = one_man();
    let own = |s: &str| all(&w, i, &Request::OwnWork(s.into()));
    assert_eq!(all(&w, i, &Request::SpecialTeams), [On::Units]);
    assert_eq!(all(&w, i, &Request::PlayHurt), [On::Hurt]);
    for (s, on) in [
        ("playing special teams", vec![On::Units]),
        ("covering kicks this season", vec![On::Units]),
        ("playing through the injury", vec![On::Hurt]),
        ("playing special teams and going to class", vec![On::Class, On::Units]),
    ] {
        let mut got = own(s);
        got.sort_by_key(|x| format!("{x:?}"));
        assert_eq!(got, on, "{s}");
    }
    let ask = |s: &str| all(&w, i, &Request::Other(s.into()));
    assert_eq!(ask("get the freshmen on special teams"), []);
    assert_eq!(ask("be a gunner for us"), [On::Units]);
}

/// A starter who said yes covers kicks, and a man who coasts through the
/// week's work comes off the units.
#[test]
fn a_yes_to_special_teams_puts_him_on_the_units() {
    let (mut w, i) = one_man();
    makeup(&mut w, i, 20.0);
    w.people[i].player.position = Position::CB;
    let (t, at) = team_with(&w, i, Position::CB);
    assert!(!kick_unit_with(&t, &[], &[], false, 11).contains(&at), "a starter is kept off them");
    let first = saturday(&w).add(7);
    schedule(&mut w, first, 6);
    let done = yes(&mut w, i, &Request::SpecialTeams);
    assert!(done[0].contains("his word to play special teams"), "{done:?}");
    weeks(&mut w, 1);
    let plays = |w: &World| {
        let mut one = t.clone();
        field::mark(w, &mut one, w.today);
        kick_unit_with(&one, &[], &[], false, 11).contains(&at)
    };
    w.training.words[0].ahead = Some((w.today, 3, 3));
    assert!(plays(&w), "he works at it");
    w.training.words[0].ahead = Some((w.today, 1, 3));
    assert!(!plays(&w), "he coasts");
    // The sheet has one row a week with a game.
    weeks(&mut w, 3);
    let x = &w.training.words[0];
    assert_eq!(x.weeks.len(), 3, "{:?}", x.weeks);
    assert!(x.weeks.iter().all(|y| y.due == 3));
    // It ends with the season.
    weeks(&mut w, 8);
    assert!(w.training.words[0].end.is_some());
}

/// A quarterback, a lineman and a kicker: nothing to hold them to, and you
/// are told why.
#[test]
fn some_men_have_no_place_on_them() {
    for p in [Position::QB, Position::OT, Position::K] {
        let (mut w, i) = one_man();
        w.people[i].player.position = p;
        let done = yes(&mut w, i, &Request::SpecialTeams);
        assert!(w.training.words.is_empty());
        assert!(done[0].contains("changes nothing"), "{done:?}");
    }
}

/// Your own word that he was off special teams ends when he says yes.
#[test]
fn it_lets_you_off_your_word_that_he_is_off_them() {
    use crate::world::folk::usage::{Usage, What};
    let (mut w, i) = one_man();
    let id = w.people[i].player.id;
    let off = Usage { what: What::Teams, n: 0.0, most: true, ..Usage::default() };
    let offer = crate::world::folk::persona::terms::Offer { terms: vec![off], ..Default::default() };
    let deals = crate::world::folk::persona::deals::Deals { wants: &crate::world::folk::persona::people::People };
    crate::world::folk::persona::deals::agree(&mut w, &deals, Them::Player(id), &offer);
    let open = |w: &World| {
        w.folk
            .promises
            .iter()
            .filter(|p| p.to == PromiseTo::Player(id) && p.kept.is_none())
            .filter(|p| p.terms.usage.is_some_and(|u| u.what == What::Teams))
            .count()
    };
    assert_eq!(open(&w), 1);
    yes(&mut w, i, &Request::SpecialTeams);
    assert_eq!(open(&w), 0);
}

/// Nobody plays on a head injury or a torn ligament, and a part that has
/// only begun to heal waits, whatever he said: no word broken.
#[test]
fn the_medical_staff_decides_first() {
    for kind in [InjuryKind::Concussion, InjuryKind::Acl, InjuryKind::Neck] {
        let (mut w, i) = one_man();
        hurts(&mut w, i, kind, 42, 0);
        let done = yes(&mut w, i, &Request::PlayHurt);
        assert!(done[0].contains("isn't his call or yours"), "{done:?}");
        assert!(w.training.words.is_empty());
        // The same with a yes from before he was hurt.
        let (mut w, i) = one_man();
        let id = w.people[i].player.id;
        yes(&mut w, i, &Request::PlayHurt);
        hurts(&mut w, i, kind, 42, 30);
        let sat = saturday(&w);
        schedule(&mut w, sat, 1);
        w.today = sat.add(-2);
        field::day(&mut w, sat.add(-2));
        assert!(w.training.hurt_on(id, sat).is_some(), "{kind:?}");
        assert!(w.training.words[0].weeks.is_empty());
    }
    let (mut w, i) = one_man();
    let id = w.people[i].player.id;
    hurts(&mut w, i, InjuryKind::Hamstring, 42, 3);
    yes(&mut w, i, &Request::PlayHurt);
    let sat = saturday(&w);
    schedule(&mut w, sat, 1);
    w.today = sat.add(-1);
    field::day(&mut w, sat.add(-1));
    assert!(w.training.hurt_on(id, sat).is_some());
    assert!(w.training.words[0].weeks.is_empty(), "no word broken: they won't let him");
}

/// Healed far enough, the tough man goes and plays below himself on it; the
/// man who isn't sits more often.
#[test]
fn whether_he_plays_hurt_is_the_man() {
    let (mut w, i) = one_man();
    let id = w.people[i].player.id;
    let first = w.today;
    let sat = first.add(1);
    schedule(&mut w, sat, 1);
    let mut went = |tough: f64, comp: f64| {
        (0..200)
            .filter(|&n| {
                fresh(&mut w, 5000 + n, first);
                w.people[i].player.attributes.set(Attr::Toughness, tough);
                w.people[i].player.personality.competitiveness = comp;
                hurts(&mut w, i, InjuryKind::AnkleSprain, 21, 19);
                yes(&mut w, i, &Request::PlayHurt);
                field::day(&mut w, first);
                assert_eq!(w.training.words[0].weeks.len(), 1);
                let goes = w.training.hurt_on(id, sat).is_none();
                assert_eq!(goes, w.training.words[0].weeks[0].done == 1);
                if goes {
                    // Below himself on it, and it can go again.
                    let (t, at) = team_with(&w, i, Position::RB);
                    let mut m = t.clone();
                    field::mark(&w, &mut m, sat);
                    let sum = |t: &GameTeam| Attr::ALL.iter().map(|&a| t.players[at].attrs.get(a)).sum::<f64>();
                    assert!(sum(&m) < sum(&t));
                }
                goes
            })
            .count()
    };
    let (soft, tough) = (went(35.0, 5.0), went(85.0, 16.0));
    println!("of 200 cleared: soft {soft}, tough {tough}");
    assert!(soft + 40 < tough, "{soft} {tough}");
}

/// In a game: hurt and back in counts as his word kept, and his word is in
/// the staff's call.
#[test]
fn he_argues_his_way_back_in() {
    let (mut w, i) = one_man();
    let id = w.people[i].player.id;
    let norm = crate::game::rules::trait_norm(Level::FBS, Attr::Toughness);
    w.people[i].player.attributes.set(Attr::Toughness, norm);
    yes(&mut w, i, &Request::PlayHurt);
    let (mut t, at) = team_with(&w, i, Position::RB);
    field::mark(&w, &mut t, w.today);
    assert!(t.players[at].grit > 0.05, "{}", t.players[at].grit);
    let hit = |kind, plays_on| Injury {
        side: 0,
        p: at,
        id,
        kind,
        weeks: 1.0,
        plays_on,
        back: None,
        cause: Default::default(),
        held: false,
        again: None,
        played: 0,
    };
    let d = w.today;
    field::hurt_in_game(&mut w, d, &hit(InjuryKind::AnkleSprain, false));
    assert!(w.training.words[0].weeks.is_empty());
    field::hurt_in_game(&mut w, d, &hit(InjuryKind::AnkleSprain, true));
    assert_eq!(w.training.words[0].weeks.len(), 1);
}

/// A man whose word was never needed broke nothing.
#[test]
fn a_season_without_a_hurt_ends_it_quietly() {
    let (mut w, i) = one_man();
    let trust = w.people[i].trust;
    yes(&mut w, i, &Request::PlayHurt);
    let until = w.training.words[0].until;
    let n = w.today.days_to(until) / 7 + 2;
    weeks(&mut w, n);
    assert_eq!(w.training.words[0].end.map(|e| e.0), Some(End::Closed));
    assert_eq!(w.people[i].trust, trust);
}

/// His word to be there: he comes to weeks he would have skipped, and is
/// less ready to hold out.
#[test]
fn a_yes_to_reporting_brings_him_in() {
    let (mut w, i) = one_man();
    // College men have no camp to skip.
    let done = yes(&mut w, i, &Request::Report);
    assert!(done[0].contains("camp isn't a choice"), "{done:?}");
    assert!(w.training.words.is_empty());
    let id = w.people[i].player.id;
    let d = w.today;
    let share = |w: &World| (0..2000).filter(|&k| field::comes(w, &w.people[i], d, k * 7919)).count();
    w.people[i].stage = Stage::HighSchool;
    let mut with = |x: f64| {
        fresh(&mut w, 5000, d);
        makeup(&mut w, i, x);
        let before = share(&w);
        give(&mut w, id, On::Report, Effort::Does).unwrap();
        assert_eq!(w.training.words.len(), 1);
        (before, share(&w), field::ready_to_report(&w, i, d))
    };
    let (low, high) = (with(4.0), with(17.0));
    println!("weeks of 2000 without and with his word, and his push to hold out: low {low:?}, high {high:?}");
    assert!(low.1 > low.0 && high.1 > high.0 && high.1 > low.1);
    assert!(high.2 > low.2 && high.2 <= 0.3);
    fresh(&mut w, 5000, d);
    give(&mut w, id, On::Report, Effort::Does).unwrap();
    field::came(&mut w, d, true, &[]);
    assert!(field::there(&w, id));
    field::came(&mut w, d, true, &[id]);
    assert!(!field::there(&w, id));
    weeks(&mut w, 1);
    assert_eq!(w.training.words[0].weeks.last().map(|y| (y.done, y.due)), Some((0, 1)));
}

/// An NFL man: a holdout who says yes comes in from any talk; one who isn't
/// holding out gives his word up to report day, and a holdout then breaks it.
#[test]
fn a_pros_yes_to_reporting_is_held_to_camp() {
    use crate::world::pro::Status;
    use crate::world::pro::market::Hold;
    let (mut w, t) = crate::tests::persona_negotiate::nfl_world();
    w.today = Date::ymd(w.dates.season, 5, 3);
    let ours = |w: &World, i: usize| w.people[i].pro.as_ref().is_some_and(|c| c.status == Status::Roster);
    let i = *w.clubs[t].roster.iter().find(|&&i| ours(&w, i)).unwrap();
    let hold = |w: &World| w.people[i].pro.as_ref().unwrap().hold;
    w.people[i].pro.as_mut().unwrap().hold = Hold::Out;
    let done = yes(&mut w, i, &Request::Report);
    assert_eq!(hold(&w), Hold::None, "{done:?}");
    assert!(w.training.words.is_empty());
    let done = yes(&mut w, i, &Request::Report);
    assert!(done[0].contains("report to camp"), "{done:?}");
    assert_eq!(w.training.words[0].until, w.dates.veterans_report);
    let d = w.today;
    field::came(&mut w, d, true, &[]);
    weeks(&mut w, 1);
    assert_eq!(w.training.words[0].weeks.len(), 1);
    // He stays away on the day itself.
    w.people[i].pro.as_mut().unwrap().hold = Hold::Out;
    w.today = w.dates.veterans_report;
    weeks(&mut w, 1);
    assert_eq!(w.training.words[0].end.map(|e| e.0), Some(End::Broken));
}

/// A man with no word plays as he always did.
#[test]
fn no_word_changes_nothing() {
    let (w, i) = one_man();
    let (t, _) = team_with(&w, i, Position::RB);
    let mut m = t.clone();
    field::mark(&w, &mut m, w.today);
    let one = |t: &GameTeam| t.players.iter().map(|p: &GamePlayer| (p.units, p.grit)).collect::<Vec<_>>();
    assert_eq!(one(&t), one(&m));
    assert!(one(&t).iter().all(|x| *x == (false, 0.0)));
}

/// The sizes: 600 men on each road, printed for the how-it-works page.
#[test]
#[ignore]
fn field_sizes() {
    let (mut w, i) = one_man();
    let id = w.people[i].player.id;
    let d = w.today;
    let first = saturday(&w).add(7);
    schedule(&mut w, first, 12);
    let (mut t, _) = team_with(&w, i, Position::RB);
    t.players.retain(|p| p.id == id);
    let at = 0;
    for x in [15.0, 10.0, 5.0] {
        let mut units = 0;
        let mut weeks_on = 0;
        for n in 0..600 {
            fresh(&mut w, 9000 + n, d);
            makeup(&mut w, i, x);
            yes(&mut w, i, &Request::SpecialTeams);
            for _ in 0..12 {
                weeks(&mut w, 1);
                let mut one = t.clone();
                field::mark(&w, &mut one, w.today);
                units += usize::from(one.players[at].units);
                weeks_on += 1;
            }
        }
        println!("units, work ethic {x}: on them {:.1}% of weeks", 100.0 * units as f64 / weeks_on as f64);
    }
    schedule(&mut w, d.add(1), 1);
    let norm = crate::game::rules::trait_norm(w.people[i].level(&w.programs), Attr::Toughness);
    for (t, c) in [(10.0, 15.0), (0.0, 10.0), (-10.0, 5.0)] {
        for (gone, part) in [(13, "two thirds"), (18, "nine tenths")] {
            let mut goes = 0;
            let mut ruled = 0;
            for n in 0..600 {
                fresh(&mut w, 9000 + n, d);
                w.people[i].player.attributes.set(Attr::Toughness, norm + t);
                w.people[i].player.personality.competitiveness = c;
                hurts(&mut w, i, InjuryKind::Bruise, 21, gone);
                yes(&mut w, i, &Request::PlayHurt);
                field::day(&mut w, d);
                ruled += w.training.words[0].weeks.len();
                goes += w.training.words[0].weeks.iter().filter(|y| y.done == 1).count();
            }
            println!("hurt, toughness {t:+} drive {c}, {part} healed: cleared {ruled} of 600, goes {goes}");
        }
    }
    w.people[i].stage = Stage::HighSchool;
    for x in [15.0, 10.0, 5.0] {
        let (mut came, mut plain, mut push) = (0, 0, 0.0);
        for n in 0..600u64 {
            fresh(&mut w, 9000 + n as u32, d);
            makeup(&mut w, i, x);
            plain += (0..10).filter(|k| field::comes(&w, &w.people[i], d, n * 7919 + k * 104_729)).count();
            give(&mut w, id, On::Report, Effort::Does).unwrap();
            came += (0..10).filter(|k| field::comes(&w, &w.people[i], d, n * 7919 + k * 104_729)).count();
            push += field::ready_to_report(&w, i, d) / 600.0;
        }
        println!(
            "report, work ethic {x}: comes {:.1}% without, {:.1}% with; push -{push:.2}",
            plain as f64 / 60.0,
            came as f64 / 60.0
        );
    }
}
