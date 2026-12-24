//! Moving down to a junior college and back up (Cain 2026-12-24, from a
//! played year: seniors left for a junior college in January and signed
//! with a big school days later). A junior college plays nobody who has
//! used its two seasons, and a man who comes down spends his fall there
//! before a four-year school can sign him.

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::world::clock::PortalWindow;
use crate::world::data::Division;
use crate::world::front_office::college as desk;
use crate::world::ground::movers;
use crate::world::recruiting::{self, SignStage};
use crate::world::{PortalEntry, Stage, World, eligibility, ncaa};

/// An ordinary FBS school that isn't yours, and a junior college.
fn schools(w: &World) -> (usize, usize) {
    let mine = w.seat.and_then(|s| s.program);
    let find = |d: Division| {
        (0..w.programs.len())
            .find(|&j| {
                Some(j) != mine
                    && w.programs[j].plays(w.year)
                    && w.programs[j].division == d
                    && ncaa::takes_transfers(&w.programs[j])
            })
            .unwrap()
    };
    (find(Division::FBS), find(Division::JUCO))
}

/// The best high school player left, now a college man at `path`'s last
/// school with `seasons` used and a fall on each roster in `falls`.
fn man(w: &mut World, path: &[usize], falls: &[usize], seasons: u32) -> usize {
    let year = w.dates.season;
    let i = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && !w.people[i].player.position.is_specialist())
        .max_by(|&a, &b| w.people[a].player.overall().total_cmp(&w.people[b].player.overall()).then(b.cmp(&a)))
        .unwrap();
    let c = *path.last().unwrap();
    let p = &mut w.people[i];
    p.stage = Stage::College;
    p.college = Some(c);
    p.path = path.to_vec();
    p.juco = true;
    p.class_of = year;
    p.college_seasons = seasons;
    p.bg.gpa = 3.4;
    p.college_staff =
        falls.iter().enumerate().map(|(k, &f)| (year + 1 - (falls.len() - k) as i32, f, None, None)).collect();
    w.programs[c].roster.push(i);
    i
}

#[test]
fn a_man_who_comes_down_plays_his_fall_before_he_moves_up() {
    let mut w = seat("scholarship");
    w.add_class_aged(18);
    let (big, juco) = schools(&w);
    // He left the big school this month; the other two had their fall at a
    // junior college, one of them after coming down a year ago; the last
    // has moved up already.
    let fresh = man(&mut w, &[big, juco], &[big], 1);
    let own = man(&mut w, &[juco], &[juco], 1);
    let after = man(&mut w, &[big, juco], &[big, juco], 2);
    let up = man(&mut w, &[juco, big], &[juco], 1);
    // A first-year who enrolled in June has no fall behind him yet.
    let first = man(&mut w, &[juco], &[], 0);
    // One went up in January after a junior college fall and came straight
    // back down, to another junior college: that fall was before he went up.
    let other =
        (0..w.programs.len()).find(|&j| j != juco && w.programs[j].division == Division::JUCO).expect("a second one");
    let bounced = man(&mut w, &[juco, big, other], &[juco], 1);
    let is = |i: usize| eligibility::juco_player(&w.people[i], &w.programs);
    assert_eq!([fresh, own, after, up, first].map(is), [false, true, true, false, true]);
    assert!(!is(bounced));
    // Every reader says the same: the coaches' calls, the board and the
    // recruit's file.
    let mover = |i: usize| movers::mover(&w, &w.people[i]);
    assert_eq!([fresh, own, after, up, first].map(mover), [false, true, true, false, false]);
    let recruit = |i: usize| desk::is_juco_recruit(&w.programs, &w.people[i]);
    assert_eq!([fresh, own, after, up].map(recruit), [false, true, true, false]);
    assert!(desk::recruitable(&w, fresh).is_err() && desk::recruitable(&w, up).is_err());
    assert!(desk::recruitable(&w, own).is_ok());
    // February's signing day, with your offer out to the two who may sign.
    // Two years out of high school, a man in its pool whom nobody signs
    // leaves football; one who has just come down isn't in it.
    for i in [fresh, after] {
        w.people[i].class_of -= 1;
    }
    for i in [own, after] {
        let id = w.people[i].player.id;
        desk::offer(&mut w, id).unwrap();
    }
    let id = w.people[fresh].player.id;
    assert!(desk::offer(&mut w, id).is_err(), "you can't offer him either");
    let season = w.dates.season;
    recruiting::signing_stage(&mut w, SignStage::Final, season);
    let signed = |i: usize| w.people[i].cal.signed.map(|s| s.program);
    assert_eq!(signed(fresh), None, "he owes the junior college his fall");
    assert_eq!((w.people[fresh].stage, w.people[fresh].college), (Stage::College, Some(juco)), "and he stays there");
    for i in [own, after] {
        let to = signed(i).expect("his junior college film earns a move up");
        assert_ne!(w.programs[to].division, Division::JUCO);
    }
}

#[test]
fn no_junior_college_takes_a_man_who_used_its_two_seasons() {
    let mut w = seat("scholarship");
    w.add_class_aged(20);
    let (big, juco) = schools(&w);
    let year = w.year;
    let men: Vec<usize> = [1, 2, 3].iter().map(|&n| man(&mut w, &[big], &[big], n)).collect();
    for (k, &i) in men.iter().enumerate() {
        let p = &mut w.people[i];
        p.class_of = year - 1 - k as i32;
        p.last_role = Some(PlayingTime::Backup);
        // They want out, so the window makes its market; and they'd play
        // anywhere, however far down.
        p.cal.lean = 1.0;
        p.player.personality.love_of_game = 20.0;
    }
    let close = w.today.add(20);
    recruiting::portal_open(&mut w, PortalWindow::Winter, close);
    assert!(w.portal_market.is_some(), "the window opened a market");
    let today = w.today;
    for &i in &men {
        let p = &mut w.people[i];
        p.cal.portal = Some(PortalEntry {
            entered: today,
            decide_by: today.add(10),
            why: "playing time",
            held: false,
            looking: false,
        });
        if !w.portal_pending.contains(&i) {
            w.portal_pending.push(i);
        }
        // Each has an old coach at the junior college who wants him, a tie
        // that skips a staff's depth read: only the rule can stop it.
        let player = w.people[i].player.id;
        w.coach_follows.push((player, juco, 0.5));
    }
    let there =
        |w: &World, i: usize| recruiting::portal_race(w, i).iter().any(|r| w.programs[r.0].division == Division::JUCO);
    assert_eq!([0, 1, 2].map(|k| there(&w, men[k])), [true, false, false]);
    // The season just played counts before January 2 settles it.
    w.people[men[0]].cal.count_pending = true;
    assert!(!there(&w, men[0]), "one season used and one waiting to be counted");
}
