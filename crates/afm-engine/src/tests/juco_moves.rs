//! Moving down to a junior college and back up (Cain 2026-12-24, from a
//! played year: seniors left for a junior college in January and signed
//! with a big school days later). A junior college plays nobody who has
//! used its two seasons, and a man who comes down spends his fall there
//! before a four-year school can sign him.
//!
//! The road out of one (final college pass, piece 14): his junior college
//! football ends with its second season, not two years after high school; a
//! man with a season left goes back unless a four-year school is worth more
//! to him; and a Division III place costs his family a private college's
//! price.

use super::legacy::seat;
use crate::calendar::Date;
use crate::calendar::anchors::{early_signing, signing_day};
use crate::player::PlayingTime;
use crate::same::Same;
use crate::world::clock::PortalWindow;
use crate::world::data::Division;
use crate::world::front_office::college as desk;
use crate::world::ground::movers;
use crate::world::juco_road::{self, Road};
use crate::world::recruiting::{self, SignStage};
use crate::world::scouting::services;
use crate::world::{CommitTiming, PortalEntry, Stage, World, eligibility, ncaa, spot_room};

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
        .max_by(|&a, &b| w.people[a].player.overall().same_cmp(&w.people[b].player.overall()).then(b.cmp(&a)))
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

/// Makes `j` a small college with places at his position, the only
/// four-year school that can admit him.
fn only_school(w: &mut World, j: usize, i: usize) {
    let pos = w.people[i].player.position;
    let here: Vec<usize> = w.programs[j].roster.clone();
    let rivals: Vec<usize> = here.into_iter().filter(|&x| w.people[x].player.position == pos).collect();
    for x in rivals {
        w.people[x].stage = Stage::Done;
        w.people[x].college = None;
    }
    w.rebuild_rosters();
    w.programs[j].division = Division::NAIA;
    for (_, prog) in w.programs.iter_mut().enumerate().filter(|x| x.0 != j) {
        prog.admissions_bar = 5.0;
        prog.special_admits = 0;
    }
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

#[test]
fn a_season_left_brings_him_back_however_long_he_has_been_there() {
    let mut w = seat("scholarship");
    w.add_class_aged(18);
    let (_, juco) = schools(&w);
    // Nobody can admit any of them. The first played one season in two or
    // three years there, the second both of his.
    let men: Vec<usize> = [(1, 2), (1, 3), (2, 2), (2, 3)]
        .iter()
        .map(|&(seasons, falls)| {
            let i = man(&mut w, &[juco], &vec![juco; falls], seasons);
            w.people[i].class_of -= falls as i32 - 1;
            w.people[i].bg.gpa = 1.0;
            i
        })
        .collect();
    assert_eq!([0, 1, 2, 3].map(|k| juco_road::finished(&w.people[men[k]])), [false, false, true, true]);
    let season = w.dates.season;
    recruiting::signing_stage(&mut w, SignStage::Final, season);
    for &i in &men[..2] {
        let p = &w.people[i];
        assert_eq!((p.stage, p.college), (Stage::College, Some(juco)), "his last season is still to come");
        assert!(!p.cal.late && p.cal.signed.is_none());
        assert!(!p.notes.iter().any(|n| n.contains("JUCO") || n.contains("went back")), "{:?}", p.notes);
    }
    for &i in &men[2..] {
        let p = &w.people[i];
        assert_eq!(p.stage, Stage::Done, "both seasons played and nobody wanted him");
        assert_eq!(p.notes.last().unwrap(), "Never earned a move up from JUCO and left football.");
    }
    // The season just played counts before January 2 settles it.
    let i = man(&mut w, &[juco], &[juco, juco], 1);
    assert!(!juco_road::finished(&w.people[i]));
    w.people[i].cal.count_pending = true;
    assert!(juco_road::finished(&w.people[i]));
}

#[test]
fn he_goes_back_unless_a_school_is_worth_more_to_him() {
    use Division::{D2, D3, FCS, NAIA};
    let road = |back: Option<f64>, staffs: u32| Road { back, again: juco_road::again(staffs), div3: false };
    // Many staffs have a place for him, so he can count on one next winter:
    // the season at home against the school's.
    let back = road(Some(1.0), 20);
    assert!(back.takes(D2, 1.1, 0.0, 2) && !back.takes(D2, 0.9, 0.0, 2));
    assert!(!back.takes(D3, 5.0, 0.0, 2), "a place he can't pay for");
    // A Division I scholarship is what the season was for.
    assert!(back.takes(FCS, 0.5, 0.77, 2), "he isn't turning that down");
    // The fewer there are, the more the one he has counts, and the more so
    // the more football he would have left after next season.
    let one = road(Some(1.0), 1);
    assert!(one.takes(D2, 0.7, 0.0, 2), "the only one after him");
    assert!(!one.takes(D2, 0.3, 0.0, 2), "but not any place at all");
    assert!(one.takes(D2, 0.5, 0.0, 3) && !one.takes(D2, 0.5, 0.0, 1));
    let sure: Vec<f64> = (1..6).map(juco_road::again).collect();
    assert!(sure[0] > 0.5 && sure.windows(2).all(|x| x[0] < x[1]) && sure[4] < 1.0, "{sure:?}");
    assert_eq!(juco_road::again(0), sure[0], "the school that asks is one of them");
    let done = road(None, 0);
    assert!(done.takes(NAIA, -1.0, 0.0, 1), "with no season left he takes what there is");
    assert!(!done.takes(D3, 5.0, 0.0, 1));
    assert!(Road { div3: true, ..road(None, 0) }.takes(D3, -1.0, 0.0, 1));
    // What his page says of each winter.
    let line = |road: &Road, offers: &[Division]| road.went_back(offers.iter().copied(), 19, "Blinn");
    assert_eq!(line(&back, &[]), None);
    assert_eq!(line(&back, &[D3, D3]), None, "no offer he could have taken");
    let said = line(&back, &[D3, D2]).unwrap();
    assert_eq!(
        said,
        "At 19 he had an offer from a four-year school and went back to Blinn for the season he had left there."
    );
    assert!(line(&back, &[NAIA, D2]).unwrap().contains("offers from four-year schools"));
    let end = |road: &Road, offers: &[Division]| road.ended(offers.iter().copied());
    assert_eq!(end(&done, &[D3, D3]), juco_road::ONLY_DIV3);
    for offers in [&[][..], &[D3, D2][..]] {
        assert!(end(&done, offers).starts_with("Never earned a move up"), "{offers:?}");
    }
    assert!(end(&Road { div3: true, ..road(None, 0) }, &[D3]).starts_with("Never earned a move up"));
}

#[test]
fn on_signing_day_a_season_at_home_is_set_against_your_offer() {
    // A junior college man with your offer in hand and nobody else after
    // him; your school is a small one. `home` is how much his junior
    // college holds him: his brother plays there.
    let day = |seasons: u32, home: bool| {
        let mut w = seat("scholarship");
        w.add_class_aged(18);
        let mine = w.seat.and_then(|s| s.program).unwrap();
        let (_, juco) = schools(&w);
        let i = man(&mut w, &[juco], &[juco], seasons);
        only_school(&mut w, mine, i);
        if home {
            let p = &mut w.people[i];
            p.family.older_brother_at = Some(juco);
            p.childhood_team = Some(juco as u16);
            p.family.decider_wants.close_to_home = 6.0;
            p.home_state = w.programs[juco].state;
            p.stay_home = 3.0;
        }
        let id = w.people[i].player.id;
        desk::offer(&mut w, id).unwrap();
        let season = w.dates.season;
        recruiting::signing_stage(&mut w, SignStage::Final, season);
        let p = w.people[i].clone();
        let said = w.front_office.log.iter().any(|m| m.text.contains("turned down your offer and goes back"));
        assert_eq!(said, p.cal.signed.is_none(), "your letter says so");
        (p, mine, juco, w.programs[juco].name(w.options.names).to_string())
    };
    for home in [false, true] {
        let (p, mine, ..) = day(2, home);
        assert_eq!(p.cal.signed.map(|s| s.program), Some(mine), "his seasons are gone, so he takes the place he has");
    }
    let (p, mine, ..) = day(1, false);
    assert_eq!(p.cal.signed.map(|s| s.program), Some(mine), "the one offer he has is sure, next winter's isn't");
    let (p, _, juco, school) = day(1, true);
    assert!(p.cal.signed.is_none(), "he turned you down");
    assert_eq!((p.stage, p.college, p.cal.late), (Stage::College, Some(juco), false));
    let last = p.notes.last().unwrap();
    assert!(last.contains("an offer from a four-year school and went back to") && last.contains(&school), "{last}");
}

#[test]
fn he_can_sign_with_a_small_college_at_midyear() {
    // December's period is a junior college man's own too: the ones ready
    // to go sign with a small college then and are there in January, the
    // others wait for February.
    for (timing, sign) in [(CommitTiming::Early, true), (CommitTiming::Late, false)] {
        let mut w = seat("scholarship");
        w.add_class_aged(18);
        let mine = w.seat.and_then(|s| s.program).unwrap();
        let (_, juco) = schools(&w);
        // (A new head coach has half of them wait to meet him.)
        w.programs[mine].hc_changed = 0;
        let men: Vec<usize> = (0..3).map(|_| man(&mut w, &[juco], &[juco, juco], 2)).collect();
        for &i in &men {
            w.people[i].cal.commit_timing = Some(timing);
            only_school(&mut w, mine, i);
            let id = w.people[i].player.id;
            desk::offer(&mut w, id).unwrap();
        }
        let season = w.dates.season;
        recruiting::signing_stage(&mut w, SignStage::Early, season);
        let there = |&i: &usize| w.people[i].cal.signed.is_some_and(|s| s.program == mine && s.early_enrollee);
        let signed = men.iter().filter(|x| there(x)).count();
        // (One in 33 waits for February whatever he had in mind.)
        assert!(if sign { signed >= 2 } else { signed == 0 }, "{timing:?}: {signed} of 3");
    }
}

/// His high school class's signing days are long gone: his file reads the
/// winter he moves up in.
#[test]
fn he_decides_this_winter_whatever_year_he_left_high_school() {
    let mut w = seat("scholarship");
    w.add_class_aged(18);
    let (big, juco) = schools(&w);
    let season = recruiting::next_class(&w) - 1;
    let (midyear, february) = (early_signing(season).unwrap(), signing_day(season));
    let i = man(&mut w, &[juco], &[juco, juco], 1);
    w.people[i].class_of = season - 1;
    let day = |w: &mut World, timing: CommitTiming, today: Date| {
        w.today = today;
        w.people[i].cal.commit_timing = Some(timing);
        services::decision_day(w, i)
    };
    let fall = midyear.add(-30);
    assert_eq!(day(&mut w, CommitTiming::Summer(2), fall), Some(midyear));
    assert_eq!(day(&mut w, CommitTiming::Early, fall), Some(midyear));
    assert_eq!(day(&mut w, CommitTiming::Late, fall), Some(february));
    // Nobody had a place for him in December: February is next.
    assert_eq!(day(&mut w, CommitTiming::Early, midyear.add(10)), Some(february));
    // One who has not played there yet isn't looking, and a transfer has the
    // portal's day.
    let first = man(&mut w, &[juco], &[], 0);
    let transfer = man(&mut w, &[big], &[big], 1);
    for k in [first, transfer] {
        w.people[k].cal.commit_timing = Some(CommitTiming::Early);
        assert_eq!(services::decision_day(&w, k), None);
    }
}

#[test]
fn a_division_three_place_costs_his_family() {
    let mut w = seat("scholarship");
    w.add_class_aged(18);
    let mut p = w.people.iter().find(|p| p.stage == Stage::HighSchool).unwrap().clone();
    let mut share = |money: f64, gpa: f64, love: f64| {
        p.bg.money = money;
        p.bg.gpa = gpa;
        p.player.personality.love_of_game = love;
        let n = (0..4000u32).filter(|&id| {
            p.player.id = id;
            juco_road::pays_his_way(7, &p)
        });
        n.count() as f64 / 4000.0
    };
    let typical = share(0.35, 3.3, 10.3);
    assert!((0.03..0.08).contains(&typical), "about one in twenty: {typical}");
    assert!(share(0.8, 3.3, 10.3) > typical + 0.1, "money");
    assert!(share(0.35, 4.0, 10.3) > typical + 0.03, "grades");
    assert!(share(0.35, 3.3, 18.0) > typical + 0.06, "love of the game");
    assert_eq!(share(0.0, 2.8, 20.0), 0.0, "nobody to pay it");
}

#[test]
fn a_junior_college_sophomore_is_out_of_the_room_he_leaves() {
    let mut w = seat("scholarship");
    w.add_class_aged(18);
    let (big, juco) = schools(&w);
    let next = eligibility::next_season(&w);
    // One season used and two: at a four-year school both have seasons left,
    // at a junior college only the first has one.
    for (at, want) in [(big, [3, 2]), (juco, [1, 0])] {
        let left = [1, 2].map(|n| {
            let i = man(&mut w, &[at], &[at], n);
            let left = spot_room::left_at(&w, &w.people[i], next);
            if at == juco {
                let planned = eligibility::seasons_open(&w, &w.people[i], Division::JUCO, next);
                assert_eq!(planned, left as u32, "a page that plans his fall says the same");
            }
            left
        });
        assert_eq!(left, want, "{}", w.programs[at].real_name);
    }
    // Wherever he is headed he still has them all: the seasons he weighs a
    // four-year room over.
    let i = man(&mut w, &[juco], &[juco, juco], 2);
    assert_eq!(spot_room::horizon(&w, &w.people[i]), 2);
}
