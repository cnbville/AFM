//! Portal recruiting (Cain 2026-11-07): a transfer gets the options a high
//! school recruit has (a call with its pitches and a promise, a campus or
//! home visit, the offer), and a player your offer satisfies decides now
//! instead of waiting for his date or his wave (the satisfaction bar).

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::same::Same;
use crate::world::clock::PortalWindow;
use crate::world::data::Division;
use crate::world::folk::scene;
use crate::world::front_office::{college as desk, places, portal};
use crate::world::{PortalEntry, Stage, World, recruiting};

/// Your FBS program, and a good starter at another FBS program in the
/// portal, deciding in ten days, on the eve of a day your recruiting
/// calendar lets a transfer on campus.
fn entrant() -> (World, usize, usize) {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(20);
    while !w.transfer_period(mine, w.today.add(1)).unofficial_visits() {
        w.today = w.today.add(1);
    }
    let i = enter(&mut w, mine, true);
    (w, mine, i)
}

/// One more player at another FBS program, in the portal from today and
/// deciding in ten days (the window opened the first time).
fn enter(w: &mut World, mine: usize, open: bool) -> usize {
    // Not at a service academy: a third-year cadet owes his service and no
    // window takes him (`ncaa::service_owed`).
    let q = (0..w.programs.len())
        .find(|&q| {
            q != mine && w.programs[q].division == Division::FBS && !crate::world::ncaa::service_academy(&w.programs[q])
        })
        .unwrap();
    let year = w.year;
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let p = &mut w.people[i];
    p.stage = Stage::College;
    p.college = Some(q);
    p.path.push(q);
    p.class_of = year - 2;
    p.college_seasons = 2;
    p.last_role = Some(PlayingTime::Backup);
    p.cal.lean = 1.0;
    w.programs[q].roster.push(i);
    // He wants out, so the window takes him on its first day.
    if open {
        let close = w.today.add(20);
        recruiting::portal_open(w, PortalWindow::Winter, close);
    }
    let today = w.today;
    assert!(w.portal_market.is_some(), "the window opened a market");
    let e = w.people[i].cal.portal.get_or_insert(PortalEntry {
        entered: today,
        decide_by: today,
        why: "playing time",
        held: false,
        looking: false,
    });
    e.entered = today;
    e.held = false;
    e.decide_by = today.add(10);
    if !w.portal_pending.contains(&i) {
        w.portal_pending.push(i);
    }
    i
}

#[test]
fn a_transfer_takes_your_call_and_your_promise() {
    let (mut w, _, i) = entrant();
    let id = w.people[i].player.id;
    // A call needs no offer (and an offer alone may satisfy him already).
    let s = portal::call(&mut w, id).expect("a call to an entrant");
    assert!(portal::call(&mut w, id).is_err(), "one call a day");
    let sc = scene::open(&mut w, s).unwrap();
    assert!(sc.title.starts_with("A call to"), "{}", sc.title);
    assert!(sc.lines.iter().any(|l| !l.text.is_empty() && l.by == 2), "he asks first, in his own words");
    // Listen, then make a point, then promise him a starting job.
    let sc = scene::answer(&mut w, s, 709).unwrap();
    // His question may be about a group you have nothing in: your points
    // are all behind "bring up something else".
    let point =
        sc.picks.iter().chain(&sc.reach).find(|p| (7100..7300).contains(&p.code)).expect("a point to make").code;
    let sc = scene::answer(&mut w, s, point).unwrap();
    assert!(sc.picks.iter().any(|p| p.code == 7520), "a promise is on the table after the pitch");
    let sc = scene::answer(&mut w, s, 7520).unwrap();
    assert!(sc.picks.iter().any(|p| p.code == 711 && p.kind == scene::PickKind::Final), "a promise binds you");
    let sc = scene::answer(&mut w, s, 711).unwrap();
    assert!(sc.done);
    let t = w.front_office.college.portal.iter().find(|t| t.id == id).unwrap();
    assert_eq!(t.talks.len(), 1, "the call is on his file");
    assert_eq!(t.talks[0].at, 0);
    assert_eq!(t.promise.map(|p| p.0), Some(0));
}

#[test]
fn he_visits_your_campus_and_the_sit_down_waits_for_you() {
    let (mut w, mine, i) = entrant();
    // Your desk set up before the offer, as on a job's first morning.
    desk::ready(&mut w);
    let id = w.people[i].player.id;
    let days_left = w.people[i].cal.portal;
    desk::portal_offer(&mut w, id, None, None).unwrap();
    // An offer alone may satisfy him; this one wants to see the campus first.
    w.people[i].cal.portal = days_left;
    w.front_office.college.portal.iter_mut().find(|t| t.id == id).unwrap().committed = None;
    let days = portal::visit_dates(&w, id, desk::VisitKind::Official);
    let d = days.first().expect("his campus visit can be set").0;
    match portal::set_visit(&mut w, id, desk::VisitKind::Official, d) {
        Ok(_) => {
            assert!(
                w.folk.scenes.iter().any(|s| s.kind == scene::Kind::PortalVisit && s.a == id as u64 && s.date == d)
            );
            assert!(portal::set_visit(&mut w, id, desk::VisitKind::Official, d).is_err(), "one campus visit");
            w.today = d;
            desk::day(&mut w, d);
            let t = w.front_office.college.portal.iter().find(|t| t.id == id).unwrap();
            if w.people[i].cal.portal.is_some() {
                assert!(t.feel.is_some(), "the visit happened");
            }
            let _ = mine;
        }
        // He may keep his trips for others: an answer, in words.
        Err(t) => assert!(t.contains("said no"), "{t}"),
    }
}

/// Plays entrant `i` down until no other school calls him: worse than the
/// depth of every school that would (`recruiting::DepthBars`).
fn unwanted(w: &mut World, mine: usize, i: usize) {
    for play in (0..=75).rev() {
        w.people[i].last_performance = Some(play as f64).into();
        if recruiting::portal_race(w, i).iter().all(|r| r.0 == mine) {
            return;
        }
    }
    panic!("a school still calls him: {:?}", recruiting::portal_race(w, i));
}

#[test]
fn an_offer_he_cant_refuse_decides_him_now() {
    let (mut w, mine, i) = entrant();
    unwanted(&mut w, mine, i);
    let id = w.people[i].player.id;
    let today = w.today;
    let left = desk::budget(&w, mine).left.max(0.0);
    let said = desk::portal_offer(&mut w, id, Some(left.min(4.0e6)), None).unwrap();
    let t = w.front_office.college.portal.iter().find(|t| t.id == id).unwrap();
    assert!(t.committed.is_some(), "a clear overpay should decide him on the spot: {said}");
    assert_eq!(w.people[i].cal.portal.unwrap().decide_by, today, "he decides tonight, not on his date");
    recruiting::portal_day(&mut w, false);
    assert_eq!(w.people[i].college, Some(mine), "he signs with you");
}

#[test]
fn his_bar_is_his_own() {
    let (mut w, _, i) = entrant();
    let a = portal::bar(&w, i);
    // A player who loves being courted needs more.
    w.people[i].player.personality.traits.ego = 20;
    w.people[i].player.personality.traits.loyalty = 1;
    let b = portal::bar(&w, i);
    assert!(b > a, "{b} not above {a}");
    // And it falls as his date nears.
    w.today = w.people[i].cal.portal.unwrap().decide_by;
    assert!(portal::bar(&w, i) < b);
}

#[test]
fn a_recruit_your_offer_satisfies_commits_before_his_wave() {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(17);
    let class = recruiting::next_class(&w);
    let i = (0..w.people.len())
        .find(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].cal.offers.is_empty())
        .unwrap();
    let p = &mut w.people[i];
    p.class_of = class;
    // A kid who knows his mind: loyal, no ego, in love with the game.
    p.cal.commit_timing = Some(crate::world::CommitTiming::Summer(0));
    let t = &mut p.player.personality.traits;
    (t.ego, t.ambition, t.loyalty) = (1, 1, 20);
    p.player.personality.love_of_game = 20.0;
    let id = p.player.id;
    assert!(desk::hs_bar(&w, i) < 0.06, "his bar is low");
    let said = desk::offer(&mut w, id).unwrap();
    assert_eq!(w.people[i].cal.commit.map(|c| c.0), Some(mine), "he commits on the spot: {said}");
    assert!(said.contains("commits to you"), "{said}");
    assert!(w.people[i].cal.commit_timing <= Some(crate::world::CommitTiming::Early), "he signs in December");
    // A kid who waits for February and enjoys the attention holds out.
    let j = (0..w.people.len())
        .find(|&j| w.people[j].stage == Stage::HighSchool && w.people[j].cal.offers.is_empty() && j != i)
        .unwrap();
    let p = &mut w.people[j];
    p.class_of = class;
    p.cal.commit_timing = Some(crate::world::CommitTiming::Late);
    let t = &mut p.player.personality.traits;
    (t.ego, t.ambition, t.loyalty) = (20, 20, 1);
    let id = p.player.id;
    desk::offer(&mut w, id).unwrap();
    assert!(w.people[j].cal.commit.is_none(), "a lone offer doesn't clear a high bar");
}

#[test]
fn a_yes_holds_his_place_on_your_roster() {
    let (mut w, mine, a) = entrant();
    unwanted(&mut w, mine, a);
    let b = enter(&mut w, mine, false);
    // One place left on your roster.
    let season = w.portal_market.as_ref().unwrap().season;
    let limit = crate::world::ncaa::roster_limits(&w.programs[mine], season).0;
    let year = w.year;
    while recruiting::counted_rosters(&w, season)[mine] + 1 > limit {
        w.programs[mine].roster.pop();
    }
    // The test world's rosters are thin: walk the class's kids onto yours.
    let kids: Vec<usize> = (0..w.people.len()).filter(|&k| w.people[k].stage == Stage::HighSchool).collect();
    let mut kids = kids.into_iter();
    while recruiting::counted_rosters(&w, season)[mine] + 1 < limit {
        let k = kids.next().expect("enough kids to fill a roster");
        let p = &mut w.people[k];
        (p.stage, p.college, p.class_of, p.college_seasons, p.walk_on) =
            (Stage::College, Some(mine), year - 1, 1, false);
        p.path.push(mine);
        w.programs[mine].roster.push(k);
    }
    assert_eq!(recruiting::counted_rosters(&w, season)[mine] + 1, limit, "one place open");
    // B played better, so he would decide first on a usual night.
    w.people[b].last_performance = Some(w.people[a].last_performance.get().unwrap_or(60.0) + 10.0).into();
    let (ia, ib) = (w.people[a].player.id, w.people[b].player.id);
    let left = desk::budget(&w, mine).left.max(0.0);
    let said = desk::portal_offer(&mut w, ia, Some((left * 0.5).min(4.0e6)), None).unwrap();
    let committed = |w: &World, id| w.front_office.college.portal.iter().any(|t| t.id == id && t.committed.is_some());
    assert!(committed(&w, ia), "a clear overpay decides him: {said}");
    // The last place is his: B can't tell you yes too.
    let said = desk::portal_offer(&mut w, ib, Some((left * 0.5).min(4.0e6)), None).unwrap();
    assert!(!committed(&w, ib), "your roster has no place left for a second yes: {said}");
    assert!(!portal::race(&w, b).iter().any(|r| r.0 == mine), "you aren't in his race");
    // Without A's yes, the place would be open to him.
    let t = w.front_office.college.portal.iter_mut().find(|t| t.id == ia).unwrap();
    let yes = t.committed.take();
    assert!(portal::race(&w, b).iter().any(|r| r.0 == mine), "with A's place free, you are in B's race");
    w.front_office.college.portal.iter_mut().find(|t| t.id == ia).unwrap().committed = yes;
    assert!(desk::portal_pull(&mut w, ia).is_err(), "the offer he said yes to holds");
    // Both decide tonight: the one who said yes signs first.
    w.people[b].cal.portal.as_mut().unwrap().decide_by = w.today;
    recruiting::portal_day(&mut w, false);
    assert_eq!(w.people[a].college, Some(mine), "he signs with you");
    assert_ne!(w.people[b].college, Some(mine), "no place was left for him");
}

#[test]
fn a_playoff_teams_entrant_takes_your_call_once_his_team_is_out() {
    // Minor bug 373: a playoff team's entrant keeps `held` for the record
    // after his team is out and his real day is set. Your call, your visits
    // and your offer's early yes all read that flag as "still playing", so he
    // couldn't be called, visited or say yes until his decision day.
    let (mut w, mine, i) = entrant();
    unwanted(&mut w, mine, i);
    let id = w.people[i].player.id;
    let today = w.today;
    w.people[i].cal.portal.as_mut().unwrap().held = true;
    assert!(!w.people[i].cal.portal.unwrap().on_hold(), "released: he has his day");
    assert!(!portal::visit_dates(&w, id, desk::VisitKind::Official).is_empty(), "his visits can be set");
    let shut = portal::visit_rule(&w, i, desk::VisitKind::Home, today.add(1));
    assert_ne!(shut.as_deref(), Some("He isn't shopping in the portal."), "a visit is open to him");
    portal::call(&mut w, id).expect("a call to an entrant whose team is out");
    let left = desk::budget(&w, mine).left.max(0.0);
    let said = desk::portal_offer(&mut w, id, Some(left.min(4.0e6)), None).unwrap();
    let t = w.front_office.college.portal.iter().find(|t| t.id == id).unwrap();
    assert!(t.committed.is_some(), "a clear overpay decides him on the spot: {said}");
    // Still on hold (his team plays on): no day, no call, no yes.
    let (mut w, mine, i) = entrant();
    let id = w.people[i].player.id;
    let e = w.people[i].cal.portal.as_mut().unwrap();
    (e.held, e.entered, e.decide_by) = (true, recruiting::HELD, recruiting::HELD);
    assert!(w.people[i].cal.portal.unwrap().on_hold());
    let said = portal::call(&mut w, id).unwrap_err();
    assert!(said.contains("his team is still playing"), "{said}");
    assert!(portal::race(&w, i).is_empty());
    let left = desk::budget(&w, mine).left.max(0.0);
    let said = desk::portal_offer(&mut w, id, Some(left.min(4.0e6)), None).unwrap_err();
    assert!(said.contains("tampering"), "an offer before his day is tampering: {said}");
    assert!(
        w.front_office.college.portal.iter().find(|t| t.id == id).is_none_or(|t| t.committed.is_none()),
        "he says nothing until his team is out"
    );
    // Not in the portal yet, so the quiet word is still the only way to him.
    assert!(!w.people[i].cal.portal.unwrap().open(w.today));
    assert_ne!(desk::portal_contact(&mut w, id).err().as_deref(), Some("He's in the portal: you may call him openly."));
}

/// Where you stand (Cain 2026-11-14): a transfer's reasons at each program
/// add up to what it means to him, in his race's own order, and your desk
/// keeps where you stood once you've offered.
#[test]
fn a_transfers_reasons_add_up_to_his_race() {
    let (mut w, mine, i) = entrant();
    let id = w.people[i].player.id;
    // Your offer puts you in his race; your desk reads it and keeps where
    // you stood (before it asks whether he says yes).
    desk::portal_offer(&mut w, id, None, None).unwrap();
    let t = w.front_office.college.portal.iter().find(|t| t.id == id).unwrap();
    let s = t.stand.as_ref().expect("your desk kept where you stood");
    assert!(s.rows.iter().any(|r| r.program == mine), "yours is in it");
    assert!(s.rows.iter().filter(|r| r.program != mine).count() <= 3, "three others at most");
    assert!(s.rows.iter().filter(|r| r.program != mine).all(|r| r.place <= 4), "his top schools besides you");
    let race = recruiting::portal_race(&w, i);
    let reasons = portal::reasons(&w, i);
    assert!(race.iter().any(|r| r.0 == mine), "you are in his race");
    assert_eq!(race.len(), reasons.len());
    for (r, x) in race.iter().zip(&reasons) {
        assert_eq!(r.0, x.program, "the same order as his race");
        let sum: f64 = x.parts.iter().map(|p| p.0).sum();
        assert!((sum - x.total).abs() < 1e-9, "the seven add up: {sum} against {}", x.total);
        assert!((x.total - r.1).abs() < 1e-12, "the same appeal as his race");
    }
}

/// Lane J6: when a day closes your desk keeps where you stand in a
/// transfer's race (his place, how many schools, the schools ahead), and a
/// man out of every race leaves the store at the next close.
#[test]
fn the_days_close_keeps_your_place_in_his_race() {
    let (mut w, mine, i) = entrant();
    let id = w.people[i].player.id;
    // Your desk, as the day you take the job sets it up.
    desk::ready(&mut w);
    desk::portal_offer(&mut w, id, None, None).unwrap();
    // A yes on the spot is taken back: he is still shopping.
    w.front_office.college.portal.iter_mut().find(|t| t.id == id).unwrap().committed = None;
    let race = portal::race(&w, i);
    let n = race.iter().position(|r| r.0 == mine).expect("your offer puts you in his race") + 1;
    let d = w.today;
    places::close_day(&mut w, d);
    let kept = places::last(&w, id, true).expect("the close kept his race").clone();
    assert_eq!((kept.date, kept.place as usize, kept.of as usize), (d, n, race.len()));
    let ahead: Vec<u16> = race[..n - 1].iter().map(|r| r.0 as u16).collect();
    assert_eq!(kept.ahead, ahead, "the schools ahead of you, best first");
    assert!(places::last(&w, id, false).is_none(), "a transfer's race, not a recruit's");
    // Read the same day against its own close: nothing moved, nobody passed.
    let now = places::read(&race, mine, Some(&kept), d).unwrap();
    assert_eq!((now.place, now.moved, now.passed), (n, None, None));
    // Your offer pulled: out of his race, he leaves the store.
    desk::portal_pull(&mut w, id).unwrap();
    places::close_day(&mut w, d.add(1));
    assert!(places::last(&w, id, true).is_none(), "a man out of every race leaves the store");
}

/// A school's commitments not yet signed hold their places against the
/// portal (the January window, found in lane J15): its room for transfers
/// counts them, a commitment for a later class doesn't, a signee counts
/// once, and a roster its commitments fill takes no transfer, yours or an
/// AI staff's.
#[test]
fn commitments_hold_their_places_against_transfers() {
    let (mut w, mine, i) = entrant();
    unwanted(&mut w, mine, i);
    let season = w.portal_market.as_ref().unwrap().season;
    let before = recruiting::counted_rosters(&w, season);
    let today = w.today;
    let kids: Vec<usize> = (0..w.people.len())
        .filter(|&k| w.people[k].stage == Stage::HighSchool && w.people[k].cal.commit.is_none() && k != i)
        .take(5)
        .collect();
    assert_eq!(kids.len(), 5, "enough kids in the test world");
    for (n, &k) in kids.iter().enumerate() {
        let p = &mut w.people[k];
        p.cal.signed = None;
        p.cal.commit = Some((mine, today, false));
        // Three for next fall, one for the fall after, one signed already.
        p.class_of = if n == 3 { season + 1 } else { season };
    }
    let s = kids[4];
    w.people[s].cal.signed = Some(crate::world::Signed {
        program: mine,
        walk_on: false,
        date: today,
        early_enrollee: false,
        flipped: false,
        committed: Some(today),
    });
    let after = recruiting::counted_rosters(&w, season);
    assert_eq!(after[mine], before[mine] + 4, "three commitments for next fall and one signee hold places");
    // Fill your roster with commitments to the limit: no room for him.
    let limit = crate::world::ncaa::roster_limits(&w.programs[mine], season).0;
    let more: Vec<usize> = (0..w.people.len())
        .filter(|&k| w.people[k].stage == Stage::HighSchool && w.people[k].cal.commit.is_none() && k != i)
        .take(limit.saturating_sub(after[mine]))
        .collect();
    for k in more {
        let p = &mut w.people[k];
        p.cal.commit = Some((mine, today, false));
        p.class_of = season;
    }
    let (n, cap) = portal::your_room(&w).expect("a window is open");
    assert!(n >= cap, "your commitments fill your roster: {n} of {cap}");
    assert!(!recruiting::portal_race(&w, i).iter().any(|r| r.0 == mine), "no place for him at your school");
    // Force Sign: no other school calls him and your overpay would win him,
    // so the full roster is all that stands between you. You take him past it, and he signs tonight.
    let id = w.people[i].player.id;
    let left = desk::budget(&w, mine).left.max(0.0);
    desk::portal_offer(&mut w, id, Some(left.min(4.0e6)), None).unwrap();
    let yes = |w: &World| w.front_office.college.portal.iter().any(|t| t.id == id && t.committed.is_some());
    assert!(!yes(&w), "he can't say yes to a place you don't have");
    assert_eq!(portal::force_block(&w, id), None);
    portal::take_yes(&mut w, id).unwrap();
    assert!(yes(&w), "he said yes");
    assert!(portal::force_block(&w, id).is_some(), "nothing left to force");
    recruiting::portal_day(&mut w, false);
    assert_eq!(w.people[i].college, Some(mine), "he signs with you that night");
}

/// Force Sign never makes a man say yes: one your offer doesn't win stays
/// open, and the command says so.
#[test]
fn force_sign_takes_no_transfer_who_isnt_ready() {
    let (mut w, _mine, i) = entrant();
    let id = w.people[i].player.id;
    assert!(portal::take_yes(&mut w, id).is_err(), "he doesn't hold your offer");
    // A bar nobody's plain offer clears.
    let t = &mut w.people[i].player.personality.traits;
    (t.ego, t.ambition, t.loyalty) = (20, 20, 1);
    desk::portal_offer(&mut w, id, None, None).unwrap();
    let t = w.front_office.college.portal.iter().find(|t| t.id == id).unwrap();
    if t.committed.is_none() {
        assert!(portal::take_yes(&mut w, id).is_err(), "he isn't ready");
        let t = w.front_office.college.portal.iter().find(|t| t.id == id).unwrap();
        assert!(!t.forced && t.committed.is_none());
    }
}

/// An AI staff whose commitments fill its roster can push its weakest one
/// at a transfer's spot off for him (`portal_room`): only for a man who
/// would play, only a commitment its own grade puts clearly below its
/// class (never his stars: an unrated kid is not the weakest by default),
/// never at your
/// school, never by a loyal head coach, and the pull costs the program
/// with his high school and the recruits reading the news. The screens'
/// places next fall count the commitments as the portal's room does.
#[test]
fn a_full_ai_staff_pushes_a_weak_commitment_off_for_a_transfer() {
    use crate::world::portal_room::{Held, push_off};
    let (mut w, mine, i) = entrant();
    let season = w.portal_market.as_ref().unwrap().season;
    let from = w.people[i].college.unwrap();
    let a = (0..w.programs.len())
        .find(|&q| {
            q != mine && q != from && w.programs[q].division == Division::FBS && w.programs[q].head_coach.is_some()
        })
        .expect("an AI program with a head coach");
    let pos = crate::positions::Position::WR;
    w.people[i].player.position = pos;
    // Only the three commitments below in its class.
    for p in w.people.iter_mut() {
        if p.cal.commit.is_some_and(|c| c.0 == a) {
            p.cal.commit = None;
        }
        if p.cal.signed.is_some_and(|s| s.program == a) && p.stage != Stage::College {
            p.cal.signed = None;
        }
    }
    let today = w.today;
    let state = w.programs[a].state;
    let kids: Vec<usize> = (0..w.people.len())
        .filter(|&k| w.people[k].stage == Stage::HighSchool && w.people[k].cal.commit.is_none() && k != i)
        .filter(|&k| w.people[k].home_state != state)
        .take(3)
        .collect();
    assert_eq!(kids.len(), 3, "enough kids in the test world");
    // Two kids the staff grades alike and well, unrated; one it grades well
    // below them, though the services gave him four stars.
    let (good, ceil) = {
        let t = &w.people[kids[0]].player;
        (t.attributes, t.ceilings)
    };
    let lower = |a: &crate::attributes::Attributes, by: f64| {
        let mut a = *a;
        for k in 0..crate::attributes::ATTRIBUTE_COUNT {
            a.set_at(k, (a.at(k) - by).max(1.0));
        }
        a
    };
    let set_grade = |w: &mut World, k: usize, by: f64| {
        let p = &mut w.people[k].player;
        p.attributes = lower(&good, by);
        p.ceilings = lower(&ceil, by);
    };
    for (n, &k) in kids.iter().enumerate() {
        let p = &mut w.people[k];
        p.cal.signed = None;
        p.cal.commit = Some((a, today, false));
        p.cal.offers = vec![a];
        p.class_of = season;
        p.player.position = pos;
        p.stars = if n == 2 { 4 } else { 0 };
        p.camp_stars = p.stars;
        set_grade(&mut w, k, if n == 2 { 18.0 } else { 0.0 });
    }
    let weak = kids[2];
    let hs = w.people[weak].hs;
    w.programs[a].hs_pipeline.insert(hs, (0.5, w.year));

    // The screens' places next fall are the portal's room, commitments in.
    let next = crate::world::counts::places_next(&w, a, season);
    assert_eq!(next.used, recruiting::counted_rosters(&w, season)[a], "one count of next fall's places");
    assert_eq!(next.committed, 3, "the three commitments hold places");
    assert!(next.words().contains("3 by commitments not yet signed"), "{}", next.words());

    let held = Held::of(&w, season);
    // A ruthless head coach: temper and ambition high, no loyalty.
    let head = w.programs[a].head_coach.unwrap();
    let pers = &mut w.coaches[head].personality;
    (pers.temper, pers.ambition, pers.loyalty) = (20.0, 20.0, 1.0);
    let tries = |w: &mut World, held: &Held, role: PlayingTime| -> Vec<Option<usize>> {
        let base = w.people[i].player.id;
        let out = (0..40u32)
            .map(|n| {
                w.people[i].player.id = base.wrapping_add(7919 * (n + 1));
                held.pushes(w, a, i, role, 4.0)
            })
            .collect();
        w.people[i].player.id = base;
        out
    };
    let starts = tries(&mut w, &held, PlayingTime::Starter);
    let pushed = starts.iter().flatten().count();
    assert!(pushed >= 12, "a ruthless staff often makes room for a starter: {pushed} of 40");
    assert!(starts.iter().flatten().all(|&k| k == weak), "always its weakest commitment at his spot");
    assert!(tries(&mut w, &held, PlayingTime::Backup).iter().all(Option::is_none), "never for depth");
    let rotates = tries(&mut w, &held, PlayingTime::Rotation).iter().flatten().count();
    assert!(rotates < pushed, "a rotation man less often than a starter: {rotates} against {pushed}");
    assert!(held.pushes(&w, mine, i, PlayingTime::Starter, 4.0).is_none(), "your school is yours to pull");
    // A loyal, calm head coach keeps his word almost always.
    let pers = &mut w.coaches[head].personality;
    (pers.temper, pers.ambition, pers.loyalty) = (1.0, 1.0, 20.0);
    let loyal = tries(&mut w, &held, PlayingTime::Starter).iter().flatten().count();
    assert!(loyal * 4 < pushed, "a loyal coach far less often: {loyal} against {pushed}");
    let pers = &mut w.coaches[head].personality;
    (pers.temper, pers.ambition, pers.loyalty) = (20.0, 20.0, 1.0);
    // A class the staff grades alike has no commitment clearly below it to
    // push, even with the only unrated kid among four-stars.
    set_grade(&mut w, weak, 0.0);
    for &k in &kids {
        let p = &mut w.people[k];
        p.stars = if k == weak { 0 } else { 4 };
        p.camp_stars = p.stars;
    }
    let even = Held::of(&w, season);
    assert!(tries(&mut w, &even, PlayingTime::Starter).iter().all(Option::is_none), "no weak commitment");
    set_grade(&mut w, weak, 18.0);

    // The push: his commitment and offer go, and the program pays for it.
    let push0 = w.programs[a].story_push;
    assert!(push_off(&mut w, a, weak, i), "he was committed there");
    let p = &w.people[weak];
    assert!(p.cal.commit.is_none() && !p.cal.offers.contains(&a), "his commitment and offer are gone");
    assert_eq!(w.log.commits_pushed, 1);
    assert!(w.programs[a].hs_pipeline[&hs].0 < 0.5, "his high school's staff remembers");
    assert!(w.programs[a].story_push < push0, "rivals have the story");
    assert!(!push_off(&mut w, a, weak, i), "a man pushed off once can't be again");
    assert_eq!(crate::world::counts::places_next(&w, a, season).committed, 2);
}

/// A transfer's doubt in your promise reaches the voice with its real
/// reason (Cain's yes of 2026-12-12): before, the voice heard only "you'll
/// believe it when you see it" and asked to see "a depth chart", which no
/// player sees. The parts are the ones his belief is read from.
#[test]
fn a_transfer_doubts_your_promise_for_a_reason_he_can_see() {
    use crate::world::folk::claims::Ear;
    use crate::world::folk::doubt::{self, Said};
    use crate::world::folk::persona::talk::recruit;
    use crate::world::folk::pitch;
    use crate::world::folk::promise::Hearer;
    use crate::world::folk::scene::PromiseRead;
    let (mut w, mine, i) = entrant();
    let id = w.people[i].player.id;
    let s = portal::call(&mut w, id).unwrap();
    // A name on the trail for breaking your word.
    w.folk.mine.word(crate::world::folk::Name::Trail, -1.0);
    let sc = scene::open(&mut w, s).unwrap();
    for kind in ["start", "role"] {
        let (_, parts) = pitch::promise_parts(&w, &sc, kind).expect("a transfer's belief has its parts");
        assert_eq!(Some(parts.belief()), pitch::promise_belief(&w, &sc, kind), "the same belief");
        let said =
            recruit::promise_weighed(&w, &sc, &PromiseRead { kind: kind.into(), ..PromiseRead::default() }, false);
        let what = if kind == "start" { "a starting job" } else { "a real role" };
        assert!(said.starts_with(&format!("The coach promised you {what}.")), "{said}");
        assert!(!said.contains("when you see it") && !said.contains("depth chart"), "{said}");
        assert!(parts.belief() < crate::world::folk::pledge::BELIEVES, "a staff with that name is doubted");
        let likely = "from how you and the starters at your spot played last season, you would have to beat a man who played better";
        let why = doubt::why(&w, i, Hearer::Out(mine, Ear::Himself), &parts, likely, Said::You).expect("a reason");
        assert!(said.ends_with(&format!("You don't fully believe it yet: {why}")), "{said}");
    }
}

/// A transfer nobody else is after weighs your money against waiting in
/// the portal for another offer (recruit negotiation, gap 1): at what a
/// school of your level usually offers a man like him there he leads by
/// the old fixed amount, more money leads by more and enough of it commits
/// him, and a sole offer is never a lowball. Before, the lead was the fixed
/// amount whatever you put in.
#[test]
fn a_transfer_nobody_else_wants_weighs_your_money_against_waiting() {
    use crate::world::folk::persona::Them;
    use crate::world::folk::persona::talk::DEALS;
    use crate::world::folk::persona::terms::{Give, Offer, Valuing, Weighed};
    use crate::world::front_office::offer_read;
    let (mut w, mine, _) = entrant();
    w.programs[mine].collective.budget = 50_000_000.0;
    // Entrants nobody else calls: one-star backups.
    let mut alone = None;
    for _ in 0..60 {
        let i = enter(&mut w, mine, false);
        w.people[i].stars = 1;
        w.people[i].camp_stars = 1;
        unwanted(&mut w, mine, i);
        let id = w.people[i].player.id;
        if desk::portal_offer(&mut w, id, None, None).is_err() {
            continue;
        }
        if offer_read::read(&w, i, mine, None, 0.0).is_some_and(|r| r.next.is_none()) {
            alone = Some(i);
            break;
        }
    }
    let i = alone.expect("a one-star backup nobody else calls");
    let id = w.people[i].player.id;
    // An ordinary negotiator: a dollar of yours is a dollar. What he'd wait
    // for is another staff's money, so a better one leads by more on the
    // same offer (delegation step 5).
    let me = w.career.as_ref().unwrap().coach;
    w.coaches[me].ten_mut().unwrap().negotiation = 17.0;
    let (s, c) = recruiting::portal_usual(&w, mine, i);
    let better = offer_read::read(&w, i, mine, Some(s + c), 0.0).unwrap().lead;
    assert!(better > portal::ALONE, "your Negotiation counts with nobody else after him: {better}");
    w.coaches[me].ten_mut().unwrap().negotiation = 10.0;
    let read = |m: f64| offer_read::read(&w, i, mine, Some(m), 0.0).unwrap();
    let (s, c) = recruiting::portal_usual(&w, mine, i);
    let usual = s + c;
    assert!(usual > 0.0, "your school would usually pay him something");
    let at_usual = read(usual).lead;
    assert!((at_usual - portal::ALONE).abs() < 1e-6, "at the usual money, the old lead: {at_usual}");
    assert!(read(0.0).lead < at_usual, "no money leads by less than the usual");
    assert!(read(4.0 * usual).lead > at_usual, "more money leads by more");
    let top =
        crate::world::ncaa::position_nil_max(w.people[i].player.position).min(desk::budget(&w, mine).left.max(0.0));
    let commits = read(top).commits();
    let wd = DEALS.weigh(&w, Them::Player(id), &Offer { gives: vec![Give::Money(1_000.0)], ..Offer::default() });
    assert_ne!(wd, Weighed::Lowball, "a sole offer is never a lowball");
    if commits {
        desk::portal_offer(&mut w, id, Some(top), None).unwrap();
        let t = w.front_office.college.portal.iter().find(|t| t.id == id).unwrap();
        assert!(t.committed.is_some(), "money he can't get waiting decides him now");
    }
}

/// The service academies take no transfers (`ncaa::takes_transfers`): a
/// man who has played college football anywhere would start over there as
/// a first-year. No academy is in a transfer's race, and at an academy you
/// can't call, offer or quietly reach out to one, nor offer a junior
/// college mover.
#[test]
fn the_service_academies_take_no_transfers() {
    use crate::world::ncaa;
    // Your seat at Air Force, the first FBS school.
    let mut w = seat("college");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    assert!(ncaa::service_academy(&w.programs[mine]) && !ncaa::takes_transfers(&w.programs[mine]));
    w.add_class_aged(20);
    let academies: Vec<usize> = (0..w.programs.len()).filter(|&j| ncaa::service_academy(&w.programs[j])).collect();
    assert_eq!(academies.len(), 3, "Army, Navy and Air Force");
    assert!(w.programs.iter().filter(|p| !ncaa::service_academy(p)).all(ncaa::takes_transfers));
    // Several entrants, so a good one has suitors.
    let entrants: Vec<usize> = (0..6).map(|_| enter(&mut w, mine, true)).collect();
    // Each placed with a friend at Army and at a scholarship school (C16),
    // a tie that skips a staff's depth read: only the door can stop it.
    let army = academies.iter().copied().find(|&j| w.programs[j].real_name == "Army").unwrap();
    let other = (0..w.programs.len())
        .find(|&j| {
            w.programs[j].division == Division::FBS
                && ncaa::takes_transfers(&w.programs[j])
                && entrants.iter().all(|&i| w.people[i].college != Some(j))
        })
        .unwrap();
    let today = w.today;
    for &i in &entrants {
        let player = w.people[i].player.id;
        for to in [army, other] {
            w.folk.backchannel.placed.push(crate::world::folk::backchannel::Placed {
                player,
                to,
                bond: 0.3,
                made: today,
            });
        }
    }
    for &i in &entrants {
        let race = recruiting::portal_race(&w, i);
        assert!(race.iter().any(|r| r.0 == other), "the scholarship school is in his race: {race:?}");
        assert!(race.iter().all(|r| !academies.contains(&r.0)), "an academy in a transfer's race: {race:?}");
    }
    let id = w.people[entrants[0]].player.id;
    let no = |r: Result<String, String>| r.expect_err("an academy takes no transfers") == desk::NO_TRANSFERS;
    assert!(no(desk::portal_offer(&mut w, id, None, None)));
    // Your staff spends no hours on the portal's tape there.
    crate::world::scouting::portal_tape::day(&mut w, mine, today);
    assert!(crate::world::scouting::portal_tape::board(&w).is_none());
    assert!(no(portal::call(&mut w, id).map(|_| String::new())));
    assert!(w.front_office.college.portal.iter().all(|t| t.id != id), "no target was added");
    // A quiet word to a man not in the portal moves nothing.
    let k = (0..w.people.len()).find(|&k| w.people[k].stage == Stage::HighSchool).unwrap();
    {
        let year = w.year;
        let p = &mut w.people[k];
        p.stage = Stage::College;
        p.college = Some(other);
        p.class_of = year - 2;
        p.cal.lean = 0.05;
    }
    let lean = w.people[k].cal.lean;
    let kid = w.people[k].player.id;
    assert!(no(desk::portal_contact(&mut w, kid)));
    assert_eq!(w.people[k].cal.lean, lean, "his lean is untouched");
    // A junior college mover is a transfer too.
    let juco = (0..w.programs.len()).find(|&q| w.programs[q].division == Division::JUCO).unwrap();
    let m = (0..w.people.len()).find(|&m| w.people[m].stage == Stage::HighSchool).unwrap();
    {
        let p = &mut w.people[m];
        p.stage = Stage::College;
        p.college = Some(juco);
        p.juco = true;
        p.class_of = w.year - 1;
    }
    let mid = w.people[m].player.id;
    assert!(no(desk::offer(&mut w, mid)));
    // Every other school works the portal as before.
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(20);
    let i = enter(&mut w, mine, true);
    let id = w.people[i].player.id;
    desk::portal_offer(&mut w, id, None, None).expect("an offer from a scholarship school");
}

/// Room read lane RR3 (Codex A2): how you'd use a transfer pulls on his
/// race by how likely your term looks to him, the pull he gave it when you
/// said it. Before, his race read it as a plain promise of a real role with
/// no doubt in the term, so one he laughed at counted in full.
#[test]
fn a_usage_promise_keeps_its_doubt_in_his_race() {
    use crate::world::folk::usage::{self, Usage};
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    super::rosters::clear(&mut w, mine);
    w.add_class_aged(20);
    // A full room at your school, so a role with you is worth a promise.
    let mut men: Vec<usize> = (0..w.people.len()).filter(|&k| w.people[k].stage == Stage::HighSchool).collect();
    men.sort_by(|&a, &b| w.people[b].player.overall().same_cmp(&w.people[a].player.overall()).then(a.cmp(&b)));
    for &k in men.iter().take(men.len() / 3) {
        let p = &mut w.people[k];
        (p.stage, p.college, p.class_of) = (Stage::College, Some(mine), w.year - 1);
        p.path.push(mine);
        w.programs[mine].roster.push(k);
    }
    let mut i = enter(&mut w, mine, true);
    for _ in 0..40 {
        if recruiting::portal_place(&w, i, mine).is_some_and(|x| x.0 != PlayingTime::Starter) {
            break;
        }
        i = enter(&mut w, mine, false);
    }
    let id = w.people[i].player.id;
    desk::portal_offer(&mut w, id, None, None).unwrap();
    w.front_office.college.portal.iter_mut().find(|t| t.id == id).unwrap().committed = None;
    let worth = |w: &World| recruiting::portal_race(w, i).iter().find(|r| r.0 == mine).expect("your offer is out").1;
    let bare = worth(&w);
    // A line he could kick from, and one from far past anyone's range.
    let mut said = Vec::new();
    for u in [Usage::fg_line(30), Usage::fg_line(95)] {
        let likely = usage::likely(&w, i, &u);
        let (pull, belief, _) = portal::promise_usage(&mut w, id, u).expect("your promise is on his file");
        let race = worth(&w) - bare;
        assert!((race - pull).abs() < 1e-9, "his race reads what he heard: {race} against {pull}");
        said.push((likely, pull, belief));
    }
    let (sure, far) = (said[0], said[1]);
    assert!(sure.0 > 0.99 && far.0 < 0.5, "how likely each looks: {} and {}", sure.0, far.0);
    assert!(far.2 < 0.75 * sure.2, "he believes the far one less: {} against {}", far.2, sure.2);
    assert!(sure.1 > 0.0 && far.1 < 0.75 * sure.1, "and it pulls less: {} against {}", far.1, sure.1);
}

/// Room read lane RR3 (Codex A3): his decision day reads his schools as
/// your desk read them that morning. Before, his portal entry was cleared
/// first, so a man who left over a coaching change stopped weighing the
/// people more the moment he chose.
#[test]
fn why_he_left_still_counts_on_his_decision_day() {
    let (mut w, mine, i) = entrant();
    let id = w.people[i].player.id;
    // Coaches he knows are at three other schools, so each of them calls.
    let old = w.people[i].college;
    let theirs: Vec<usize> = (0..w.programs.len())
        .filter(|&j| j != mine && Some(j) != old && w.programs[j].division == Division::FBS)
        .filter(|&j| crate::world::ncaa::takes_transfers(&w.programs[j]))
        .take(8)
        .collect();
    w.coach_follows.extend(theirs.iter().map(|&j| (id, j, 0.05)));
    // He weighs little but money, so his people come next: a call reaches
    // them.
    w.people[i].family.own_wants = crate::world::background::Wants {
        money: 1.0,
        close_to_home: 0.0,
        playing_time: 0.0,
        academics: 0.0,
        development: 0.0,
        prestige: 0.0,
    };
    let today = w.today;
    let race = |w: &mut World, why: &'static str| {
        let e = w.people[i].cal.portal.as_mut().unwrap();
        (e.why, e.decide_by) = (why, today);
        recruiting::portal_race(w, i)
    };
    let plain = race(&mut w, "playing time");
    let morning = race(&mut w, "coaching change");
    assert!(!morning.is_empty(), "somebody wants him");
    assert_ne!(plain, morning, "his reason weighs in his race");
    w.portal_pending = vec![i];
    recruiting::DECIDED_ON.with(|v| *v.borrow_mut() = Some(Vec::new()));
    recruiting::portal_day(&mut w, false);
    let decided = recruiting::DECIDED_ON.with(|v| v.borrow_mut().take()).unwrap();
    let his = &decided.iter().find(|d| d.0 == id).expect("he decided today").1;
    assert_eq!(*his, morning, "the same schools at the same appeal");
    assert!(w.people[i].cal.portal.is_none_or(|e| e.looking), "his entry is closed");
}
