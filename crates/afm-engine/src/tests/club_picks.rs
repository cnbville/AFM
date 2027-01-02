//! What your NFL club's own people know of its draft picks
//! (`world::folk::persona::club`, Cain 2027-01-02: his general manager met
//! "we have 0 picks in 2026" with "our picks aren't gone for good" and knew
//! none of them). The proofs: what he knows is the league's books, pick by
//! pick; where the rest went is the trade that took them; every way back he
//! names is open and priced by the trade desk; a claim about the picks is
//! checked; and a man at an NFL club calls it the club.

use super::front_office::nfl_world;
use crate::world::World;
use crate::world::folk::cast::{CastRef, Role};
use crate::world::folk::claims::check::around;
use crate::world::folk::claims::truth::{Stated, Truth};
use crate::world::folk::persona::club::{self, Named};
use crate::world::folk::persona::knows::Topic;
use crate::world::folk::persona::talk::direction::{Kept, Steer, Subject};
use crate::world::folk::persona::{Them, knowing, office};
use crate::world::folk::scene::{Kind, Scene};
use crate::world::folk::{Team, boss::GoalKind};
use crate::world::front_office::deals;
use crate::world::pro::{bargain, trades};

fn gm(w: &World) -> Them {
    office::cast_them(w, CastRef::new(Team::seat(w).unwrap(), Role::Gm, 0))
}

/// Cain's club: every pick of the next draft gone (the first two in a trade
/// for a man on the roster, one on draft night, the rest with no trade on
/// the books), one first the year after and four picks the year after that.
fn cains(w: &mut World, me: usize) -> (i32, usize, usize, u32) {
    let first = deals::first_draft(w);
    let others: Vec<usize> =
        crate::world::franchise::active_teams_in(w, w.year).into_iter().filter(|&t| t != me).collect();
    let (a, b) = (others[0], others[1]);
    for r in 1..=7 {
        w.market.picks.owner.insert((first, r, me), if r <= 2 { a } else { b });
        if r > 1 {
            w.market.picks.owner.insert((first + 1, r, me), b);
        }
        if r > 4 {
            w.market.picks.owner.insert((first + 2, r, me), b);
        }
    }
    let man = w.people[w.clubs[me].roster[0]].player.id;
    let trade = |seller: usize, player: u32, picks: Vec<(i32, u32, usize)>, days: i32| trades::Trade {
        date: w.today.add(-days),
        buyer: me,
        seller,
        player,
        picks,
        change: None,
        // A draft night record says so.
        text: if player == u32::MAX { "They trade up to pick 12.".into() } else { String::new() },
        agreed: None,
        got: Vec::new(),
        men: Vec::new(),
    };
    let (x, y) =
        (trade(a, man, vec![(first, 1, me), (first, 2, me)], 90), trade(b, u32::MAX, vec![(first, 3, me)], 60));
    w.market.picks.trades.extend([x, y]);
    (first, a, b, man)
}

#[test]
fn the_gm_knows_what_the_club_holds_and_where_the_rest_went() {
    let (mut w, me) = nfl_world();
    let (first, a, b, man) = cains(&mut w, me);
    let him = gm(&w);
    assert_eq!(club::minds_picks(&w, him), Some(me));
    assert_eq!(
        club::count_words(&w, me),
        format!("the club has no picks in {first}, 1 in {} and 4 in {}", first + 1, first + 2)
    );
    let books = club::books(&w, me);
    let all = books.lines.join("\n");
    println!("{all}");
    assert!(all.contains(&format!("Holds in {first}: no picks at all")), "{all}");
    assert!(all.contains(&format!("Holds in {}: 1 pick (our own first)", first + 1)), "{all}");
    let name = &w.people[w.clubs[me].roster[0]].name;
    let to_a = format!("our own {first} first and second: went to the {}", w.nfl[a].name);
    let line = books.lines.iter().find(|l| l.contains(&to_a)).unwrap_or_else(|| panic!("{all}"));
    assert!(line.contains(&format!("in the trade that brought {name}")), "{line}");
    assert!(all.contains(&format!("went to the {} to move up on draft night", w.nfl[b].name)), "{all}");
    assert!(all.contains(&format!("the {} have them", w.nfl[b].name)), "the picks no trade names: {all}");
    // Everyone he names is on his card.
    assert!(books.names.contains(&Named::Club(a)) && books.names.contains(&Named::Man(man)));
    // Losing is no way back while another club owns the first.
    assert!(all.contains(&format!("Losing brings nothing back for {first}: the {}", w.nfl[a].name)), "{all}");
    // The pick book answers a question on the picks and on the club, never
    // "he doesn't know".
    assert_eq!(club::knows_picks(&w, him)[0].words, club::count_words(&w, me));
    let of_club = knowing::knows(&w, him, Topic::Club, None);
    assert!(of_club.iter().any(|k| k.words == club::count_words(&w, me)), "{of_club:?}");
}

#[test]
fn every_way_back_he_names_is_open() {
    let (mut w, me) = nfl_world();
    cains(&mut w, me);
    let books = club::books(&w, me);
    let men: Vec<usize> = books
        .names
        .iter()
        .filter_map(|n| if let Named::Man(id) = n { crate::world::folk::person(&w, *id) } else { None })
        .collect();
    let priced: Vec<&String> = books.lines.iter().filter(|l| l.contains("-round pick")).collect();
    for &i in &men {
        if priced.iter().any(|l| l.contains(&format!("{} (", w.people[i].name))) {
            assert!(bargain::movable(&w, me, i), "{} can't be traded", w.people[i].name);
            assert!(
                trades::fetches(&w, me, me, i).is_some_and(|p| p > 0.0),
                "nobody would pay for {}",
                w.people[i].name
            );
        }
    }
    let waits = books.lines.iter().any(|l| l.contains("only becomes official"));
    assert_eq!(waits, !deals::window_open(&w));
}

#[test]
fn a_club_with_its_picks_says_so() {
    let (w, me) = nfl_world();
    let all = club::books(&w, me).lines.join("\n");
    assert!(all.contains("Every one of the club's own picks is still here"), "{all}");
    assert!(!club::short(&w, me) && !all.contains("Losing brings nothing back"), "{all}");
}

#[test]
fn a_claim_about_the_picks_is_checked_on_the_leagues_books() {
    let (mut w, me) = nfl_world();
    let (first, ..) = cains(&mut w, me);
    let (y1, y2) = (first + 1, first + 2);
    for (said, truth) in [
        (format!("0 picks in {first}"), Some(Truth::True)),
        (format!("we have nothing, we have 0, picks in {first}"), Some(Truth::True)),
        ("we have no draft picks this year".to_string(), Some(Truth::True)),
        (format!("we only have one first-rounder in {y1}"), Some(Truth::True)),
        (format!("we have no picks in {first}, one in {y1} and 4 in {y2}"), Some(Truth::True)),
        (format!("our {first} first-round pick is gone"), Some(Truth::True)),
        (format!("we have three picks in {first}"), Some(Truth::False)),
        (format!("we traded our first-round pick in {y1}"), Some(Truth::False)),
        // Nothing the books answer.
        ("we'll have four picks by april".to_string(), None),
        (format!("we don't have a second-round pick until {y2}"), None),
        ("we won 4 games".to_string(), None),
        ("they pick it up fast".to_string(), None),
    ] {
        assert_eq!(club::claim(&w, me, &said), truth, "{said}");
    }
    // And his general manager hears it so.
    let s = Scene::new(Kind::Gm, w.today, "The general manager");
    let st = Stated { kind: "record".into(), value: format!("we have 0 picks in {first}"), ..Default::default() };
    let found = around::read(&w, &s, gm(&w), &st);
    assert!(found.knows && found.truth == Truth::True, "{found:?}");
}

#[test]
fn a_line_on_the_picks_keeps_the_talk_there() {
    assert!(club::on_picks("Okay, now let's talk how we're going to get picks back."));
    assert!(club::on_picks("We gave up a first-round pick for him"));
    assert!(club::on_picks("Who has our first and what did we get for it?"));
    assert!(club::on_picks("Where did the 2027 second go?") && club::on_picks("They own our third"));
    assert!(!club::on_picks("Our first game is a big one") && !club::on_picks("It's our second year here"));
    assert!(!club::on_picks("Pick your battles") && !club::on_picks("I'll pick you up at six"));
    let (w, _) = nfl_world();
    let mut s = Scene::new(Kind::Gm, w.today, "The general manager");
    assert!(!club::still_on_picks(Some(&s), "No they don't, they come from losing or trading"));
    s.you("Coach", "Let's talk about getting picks back");
    assert!(club::still_on_picks(Some(&s), "No they don't, they come from losing or trading"));
}

#[test]
fn an_nfl_boss_talks_about_the_club() {
    let (w, me) = nfl_world();
    let team = Team::Nfl(me);
    assert_eq!(team.house(), "club");
    assert_eq!(GoalKind::Clean.words(team.level()), "keep the club out of trouble");
    let money = knowing::knows(&w, gm(&w), Topic::Money, None);
    for k in &money {
        assert!(!k.words.contains("collective") && !k.words.contains("program"), "{}", k.words);
    }
    let steer = Steer { now: Some(Subject::Program), ..Default::default() };
    assert_eq!(steer.heard(true).as_deref(), Some("your lead: the club now"));
    assert_eq!(steer.heard(false).as_deref(), Some("your lead: the program now"));
    let kept = Kept { now: Some(Subject::Program), ..Default::default() };
    assert!(kept.card(true)[0].contains("the club") && !kept.card(true)[0].contains("program"));
}
