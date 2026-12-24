//! An NFL club's course in season (`pro::office::course_week`): who turns
//! into a seller or a buyer as the games are played, what injuries do to its
//! odds, and which newly signed men can be traded.

use crate::calendar::Date;
use crate::world::World;
use crate::world::nfl_year;
use crate::world::pro::money::Kind;
use crate::world::pro::office::{self, Mode};
use crate::world::pro::{Status, bargain};

/// A tiny world in season, every club with the same roster strength on
/// paper, no games played. Returns the world, your club and another.
fn season() -> (World, usize, usize) {
    let mut w = super::legacy::seat("nfl");
    let mut s = nfl_year::new_season(&w);
    s.z = vec![0.0; w.nfl.len()];
    s.staff = s.z.clone();
    s.started = true;
    w.nfl_season = Some(s);
    let d = w.dates.schedule_release;
    nfl_year::build_schedule(&mut w, d);
    w.today = w.dates.nfl_kickoff.add(5);
    let me = w.seat.and_then(|s| s.nfl_team).unwrap();
    let year = w.year;
    for p in w.people.iter_mut() {
        if let Some(k) = p.pro.as_mut().and_then(|c| c.contract.as_mut()) {
            k.signed = k.signed.min(year - 1);
        }
    }
    let t = crate::world::franchise::active_teams_in(&w, year).into_iter().find(|&t| t != me).unwrap();
    for c in w.clubs.iter_mut() {
        c.office.owner.trust = 0.6;
        c.office.owner.patience = 0.6;
        c.office.fans = 0.0;
    }
    quarterback(&mut w, t, 74.0);
    (w, me, t)
}

/// Every quarterback of the club reads `overall` (each rating the same).
fn quarterback(w: &mut World, t: usize, overall: f64) {
    for i in w.clubs[t].roster.clone() {
        if w.people[i].player.position == crate::positions::Position::QB {
            w.people[i].player.attributes = crate::attributes::Attributes::filled(overall);
        }
    }
}

fn record(w: &mut World, t: usize, wins: u32, losses: u32) {
    let s = w.nfl_season.as_mut().unwrap();
    s.wins[t] = wins;
    s.losses[t] = losses;
}

fn week(w: &mut World) -> Date {
    let d = w.today;
    office::course_week(w, d);
    d
}

fn mode(w: &World, t: usize) -> Mode {
    w.clubs[t].office.mode
}

#[test]
fn a_losing_contender_sells_and_a_winner_buys_by_the_deadline() {
    let (mut w, me, t) = season();
    // One Sunday says next to nothing: won or lost, the club reads the same.
    let mut opener = |wins: u32| {
        w.clubs[t].office.mode = Mode::Middle;
        record(&mut w, t, wins, 1 - wins);
        week(&mut w);
        mode(&w, t)
    };
    assert_eq!(opener(0), opener(1));
    w.clubs[t].office.mode = Mode::Contend;
    // Winless into November without a quarterback: next year is all it has.
    w.today = w.dates.trade_deadline.date;
    record(&mut w, t, 0, 8);
    let d = week(&mut w);
    assert_eq!(mode(&w, t), Mode::Rebuild);
    assert!(w.clubs[t].office.why.starts_with("0-8"), "{}", w.clubs[t].office.why);
    let told = |w: &World| {
        w.calendar.on(d).iter().filter(|e| e.text.contains(&w.nfl[t].name) && e.text.contains("0-8")).count()
    };
    assert_eq!(told(&w), 1, "the league hears it once");
    week(&mut w);
    assert_eq!(told(&w), 1);
    // A GM fighting for his job sells too, once the race is lost.
    w.clubs[t].office.mode = Mode::Contend;
    w.clubs[t].office.owner.trust = 0.2;
    week(&mut w);
    assert_eq!(mode(&w, t), Mode::Rebuild);
    // The club nobody gave a chance is 7-1: it buys.
    w.clubs[t].office.mode = Mode::Rebuild;
    record(&mut w, t, 7, 1);
    week(&mut w);
    assert_eq!(mode(&w, t), Mode::Contend);
    // Yours is read too, but its course is yours to tell the press.
    record(&mut w, me, 7, 1);
    w.clubs[me].office.mode = Mode::Rebuild;
    week(&mut w);
    assert_eq!(mode(&w, me), Mode::Contend);
    assert!(!w.calendar.on(d).iter().any(|e| e.text.contains("7-1") && e.text.contains(&w.nfl[me].name)));
}

#[test]
fn a_club_near_the_line_does_not_turn_back_and_forth() {
    let (mut w, _, t) = season();
    w.today = w.dates.trade_deadline.date;
    // Between the two bars a club keeps the course it is on.
    let mut held = 0;
    for wins in 0..=8 {
        record(&mut w, t, wins, 8 - wins);
        let mut after = |from: Mode| {
            w.clubs[t].office.mode = from;
            week(&mut w);
            mode(&w, t)
        };
        let (a, b, c) = (after(Mode::Contend), after(Mode::Middle), after(Mode::Rebuild));
        held += usize::from(a != c);
        // From the middle a club never goes further than one that was there.
        assert!(b == a || b == c || b == Mode::Middle, "{wins}: {a:?} {b:?} {c:?}");
        // And no record leaves a contender and a rebuild both where they were.
        assert!(!(a == Mode::Contend && c == Mode::Rebuild), "{wins}");
    }
    assert!(held <= 3, "the record decides nearly always, {held}");
}

#[test]
fn injuries_reach_the_playoff_odds() {
    let (mut w, _, t) = season();
    record(&mut w, t, 3, 3);
    let kick = bargain::race(&w, t);
    nfl_year::read_now(&mut w);
    let whole = bargain::race(&w, t);
    // His best starters go to injured reserve: the club's chart, the league
    // table and then its front office see it.
    for list in w.clubs[t].depth.clone() {
        if let Some(&i) = list.first() {
            let c = w.people[i].pro.as_mut().unwrap();
            c.status = Status::Reserve;
            c.out_weeks = 12;
        }
    }
    crate::world::pro::order_depth(&mut w, t);
    crate::world::pro::mirror(&mut w);
    assert_eq!(bargain::race(&w, t), whole, "read once a week");
    nfl_year::read_now(&mut w);
    assert!(bargain::race(&w, t) < whole, "{kick} {whole} {}", bargain::race(&w, t));
}

#[test]
fn a_man_signed_this_year_can_go_from_camp_on_at_the_bonus_he_was_paid() {
    let (mut w, _, t) = season();
    let i = *w.clubs[t].roster.iter().find(|&&i| bargain::movable(&w, t, i)).expect("a man to trade");
    let year = w.year;
    let before = bargain::reservation(&w, t, i);
    {
        let c = w.people[i].pro.as_mut().unwrap();
        c.teams = vec![t + 1, t];
        c.new_team = true;
        let k = c.contract.as_mut().unwrap();
        k.kind = Kind::Veteran;
        k.signed = year;
        for y in k.years.iter_mut() {
            y.proration = 1.0e6;
        }
    }
    assert!(bargain::settled(&w, i));
    assert!(bargain::sunk_bonus(&w, i) > 0.0);
    assert!(bargain::reservation(&w, t, i) > before, "the club wants its bonus back");
    // In the spring he stays.
    w.today = w.dates.veterans_report.add(-1);
    assert!(!bargain::settled(&w, i));
    // One the club traded for this year stays all year.
    w.today = w.dates.trade_deadline.date;
    w.people[i].pro.as_mut().unwrap().contract.as_mut().unwrap().signed = year - 1;
    assert!(!bargain::settled(&w, i));
    assert_eq!(bargain::sunk_bonus(&w, i), 0.0, "an old bonus is spent whatever the club does");
}
