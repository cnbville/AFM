//! The quiet NIL cut (summer start, section 9; Cain "yes to all",
//! 2026-12-19): next July's deal cut on your books today, the money free
//! at once, and the man kept from it until his season is over, when his
//! position coach (or you) tells him, his answer fires and his family
//! hears the same day.

use super::legacy::seat;
use crate::calendar::Date;
use crate::player::PlayingTime;
use crate::world::folk::persona::{Them, makeup};
use crate::world::front_office::{college as desk, quiet_cut as quiet};
use crate::world::{Stage, World};

/// Your program in early September, every other deal cleared, with two of
/// your players on $50,000 revenue share and a $20,000 collective deal each.
fn two_men() -> (World, usize, usize, usize) {
    let mut w = seat("scholarship");
    let j = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let you = w.career.as_ref().unwrap().coach;
    let fresh: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(2).collect();
    for &i in &fresh {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(j);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Backup);
        // His trust is in you, his head coach.
        q.trust_in = you as u32;
        w.programs[j].roster.push(i);
    }
    w.today = Date::ymd(w.dates.season, 9, 1);
    assert!(crate::world::ncaa::two_pots(w.today));
    // Room in both pots: $2M of revenue share, $3M from the boosters.
    w.programs[j].collective.budget = 5_000_000.0;
    w.programs[j].collective.school = 2_000_000.0;
    desk::fill_deals(&mut w);
    desk::clear_deals(&mut w).unwrap();
    for &i in &fresh {
        let id = w.people[i].player.id;
        desk::set_deal(&mut w, id, Some(50_000.0), Some(20_000.0)).unwrap();
    }
    (w, j, fresh[0], fresh[1])
}

#[test]
fn a_quiet_cut_frees_the_money_today_and_he_still_knows_his_old_deal() {
    let (mut w, j, i, _) = two_men();
    let id = w.people[i].player.id;
    let before = desk::budget(&w, j);
    let answers = w.front_office.college.reactions.len();
    let lean = w.people[i].cal.lean;

    // Item 1: $0 in both pots by default.
    let text = quiet::plan(&mut w, id, None, None, None).unwrap();
    assert!(text.contains("tells him on"), "{text}");

    // Item 2: the money is yours today.
    let after = desk::budget(&w, j);
    assert!((after.left - before.left - 50_000.0).abs() < 1.0, "{} -> {}", before.left, after.left);
    assert!((after.coll_left - before.coll_left - 20_000.0).abs() < 1.0);
    assert_eq!(desk::deal_of(&w, id), Some((0.0, 0.0)));

    // Item 4: he still knows his old deal, and nothing has reached him.
    assert_eq!(quiet::heard(&w, id), Some((50_000.0, 20_000.0)));
    assert!(desk::next_year_pay(&w, j)[&id] > 49_000.0, "his stay read keeps his old deal");
    assert_eq!(w.front_office.college.reactions.len(), answers, "no answer before he is told");
    assert_eq!(w.people[i].cal.lean, lean);

    // The desk keeps it from him: a number set there would tell him.
    assert!(desk::set_deal(&mut w, id, Some(5_000.0), None).is_err());
    // A raise isn't a quiet cut, and a plan's numbers can change.
    assert!(quiet::plan(&mut w, id, Some(100_000.0), None, None).is_err());
    quiet::plan(&mut w, id, Some(10_000.0), Some(0.0), None).unwrap();
    assert_eq!(quiet::heard(&w, id), Some((50_000.0, 20_000.0)), "the plan keeps what he knew");
    assert_eq!(desk::deal_of(&w, id), Some((10_000.0, 0.0)));
}

#[test]
fn taking_it_off_needs_the_money_back_on_the_books() {
    let (mut w, j, i, other) = two_men();
    let (id, oid) = (w.people[i].player.id, w.people[other].player.id);
    quiet::plan(&mut w, id, Some(0.0), Some(0.0), None).unwrap();
    // The freed room goes to the other man's raise.
    let b = desk::budget(&w, j);
    desk::set_deal(&mut w, oid, Some(50_000.0 + b.left.max(0.0)), None).unwrap();
    let no = quiet::take_off(&mut w, id).unwrap_err();
    assert!(no.contains("spent"), "{no}");
    assert!(quiet::of(&w, id).is_some(), "refused, the plan stands");

    // With the room back it comes off, and he never knew.
    desk::set_deal(&mut w, oid, Some(50_000.0), None).unwrap();
    let yes = quiet::take_off(&mut w, id).unwrap();
    assert!(yes.contains("never knew"), "{yes}");
    assert_eq!(desk::deal_of(&w, id), Some((50_000.0, 20_000.0)));
    assert!(quiet::of(&w, id).is_none());
}

#[test]
fn he_is_told_a_week_before_the_window_with_his_family_the_same_day() {
    let (mut w, j, i, _) = two_men();
    let id = w.people[i].player.id;
    quiet::plan(&mut w, id, Some(0.0), Some(0.0), None).unwrap();
    // Item 3: never later than a week before the winter window.
    let last = quiet::last_day(&w);
    assert_eq!(last, Date::ymd(w.dates.season, 12, 26).min(last));
    assert!(quiet::tell_on(&w, j) <= last);

    // The morning before: a warning, not yet told.
    w.today = last.add(-1);
    quiet::day(&mut w, j, last.add(-1));
    let q = quiet::of(&w, id).expect("not told the day before");
    assert!(q.warned);

    w.today = last;
    quiet::day(&mut w, j, last);
    assert!(quiet::of(&w, id).is_none(), "told on the last day");
    assert_eq!(quiet::any_of(&w, id).and_then(|q| q.heard), Some(last));
    // Item 6: his answer fires now, on the new number.
    let r = w.front_office.college.reactions.iter().rev().find(|r| r.id == id && r.kind == desk::MoneyKind::Deal);
    let r = r.expect("his answer");
    assert!(r.money < 1.0 && r.date == last, "{r:?}");
    assert!(desk::next_year_pay(&w, j)[&id] < 1.0, "his stay read reads the cut now");
    // Item 9: his family hears the day he does; teammates only from him.
    let rows: Vec<_> = w.folk.live.persona.grapevine.iter().filter(|h| h.about == Some(Them::Player(id))).collect();
    assert!(rows.iter().any(|h| matches!(h.to, Them::Kin(x, 0) if x == id) && h.day == last), "{rows:?}");
    assert!(rows.iter().all(|h| h.from == Them::Player(id) && h.hops == 1), "{rows:?}");
    // Once he's heard, the desk is the desk again.
    assert!(quiet::plan(&mut w, id, Some(0.0), None, None).is_err(), "his season is over");
}

#[test]
fn a_leak_tells_him_early_and_costs_a_little_trust() {
    let (mut w, j, i, _) = two_men();
    let id = w.people[i].player.id;
    quiet::plan(&mut w, id, Some(0.0), Some(0.0), Some(true)).unwrap();
    let trust = makeup::trust(&w, Them::Player(id));
    let day = w.today.add(14);
    quiet::tell_him(&mut w, j, i, day, true);
    let q = quiet::any_of(&w, id).unwrap();
    assert!(q.leaked && q.heard == Some(day));
    assert!(makeup::trust(&w, Them::Player(id)) < trust - 0.01, "heard it from someone else");
    // Told by leak, so no meeting of yours is filed for it.
    assert!(!w.folk.scenes.iter().any(|s| s.a == id as u64 && s.title.starts_with("Telling")));
}

#[test]
fn telling_him_yourself_is_a_meeting_of_yours() {
    let (mut w, j, i, _) = two_men();
    let id = w.people[i].player.id;
    quiet::plan(&mut w, id, Some(0.0), Some(0.0), None).unwrap();
    // Item 5: the switch, on the plan.
    quiet::plan(&mut w, id, None, None, Some(true)).unwrap();
    assert!(quiet::of(&w, id).unwrap().myself);
    let last = quiet::last_day(&w);
    w.today = last;
    quiet::day(&mut w, j, last);
    assert!(w.folk.scenes.iter().any(|s| s.a == id as u64 && s.title.starts_with("Telling")), "your meeting");
}

#[test]
fn a_finished_season_has_nothing_to_wait_for() {
    let (mut w, _, i, _) = two_men();
    let id = w.people[i].player.id;
    w.today = quiet::last_day(&w);
    let no = quiet::plan(&mut w, id, None, None, None).unwrap_err();
    assert!(no.contains("season is over"), "{no}");
}
