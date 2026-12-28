//! Walk-on gap W2: the service academies are not scholarship schools. The
//! academy pays every cadet's way, so nobody there is on an athletic
//! scholarship, nobody's family pays, and a walk-on can't be "put on
//! scholarship"; its players are service members, barred from NIL money;
//! and the academies stayed out of the House settlement, so they share no
//! revenue; and with no athletic aid nobody is a counter, so no
//! scholarship limit binds them and only boys who apply can sign there.

use crate::same::Same;
use crate::world::data::Division;
use crate::world::finance::college as fin;
use crate::world::ncaa::{self, Aid};
use crate::world::seat::Job;
use crate::world::{Stage, World, WorldOptions, front_office as fo};

fn empty() -> World {
    World::empty(WorldOptions { scale: 0.002, ..Default::default() })
}

fn find(w: &World, name: &str) -> usize {
    w.programs.iter().position(|p| p.real_name == name).unwrap_or_else(|| panic!("{name} is in the world"))
}

#[test]
fn academies_give_no_athletic_aid_and_stay_out_of_the_house_settlement() {
    let w = empty();
    for name in ["Army", "Navy", "Air Force"] {
        let prog = &w.programs[find(&w, name)];
        assert_eq!(prog.division, Division::FBS, "{name}");
        for season in [2010, 2024, 2025, 2030] {
            assert_eq!(ncaa::aid(prog, season), Aid::Academy, "{name} {season}");
            assert!(ncaa::no_aid_words(prog, season).is_some(), "{name} {season}");
            // A cadet off the team still has his way paid.
            assert!(ncaa::aid_kept(prog, season), "{name} {season}");
        }
        assert!(ncaa::opted_out(prog));
        // Outside the House settlement: no 105-man whole roster, no revenue
        // share, no NIL. With no athletic aid nobody is a counter, so neither
        // the 85 nor the 25 a year binds them, in any era: the academy's own
        // squad does.
        assert!(!ncaa::whole_roster_limit(prog, 2025) && !ncaa::whole_roster_limit(prog, 2030));
        for season in [2010, 2024, 2026] {
            assert_eq!(ncaa::roster_limits(prog, season), (ncaa::ACADEMY_SQUAD, ncaa::ACADEMY_SQUAD), "{name}");
        }
        assert!(!ncaa::shares_revenue(prog, 2026));
        assert_eq!(ncaa::revenue_share(prog, 2026, 60.0e6, &Default::default()), 0.0);
        assert!(!ncaa::nil_open(prog, 2026) && !ncaa::nil_open(prog, 2021));
        assert_eq!(ncaa::nil_budget(prog, 2026, 60.0e6, &Default::default()), 0.0);
    }
    // Every other FBS school is unchanged: athletic aid, the House limit,
    // revenue sharing and NIL.
    let other =
        w.programs.iter().find(|p| p.division == Division::FBS && !ncaa::service_academy(p) && p.plays(2026)).unwrap();
    assert_eq!(ncaa::aid(other, 2026), Aid::Athletic);
    assert!(ncaa::no_aid_words(other, 2026).is_none());
    assert!(!ncaa::opted_out(other) && ncaa::whole_roster_limit(other, 2025) && ncaa::shares_revenue(other, 2026));
    assert_eq!(ncaa::roster_limits(other, 2026).0, 105);
    assert!(ncaa::nil_open(other, 2026));
}

#[test]
fn an_academys_books_carry_no_scholarships_and_no_revenue_share() {
    let mut w = empty();
    let navy = find(&w, "Navy");
    let other = (0..w.programs.len())
        .find(|&j| {
            let p = &w.programs[j];
            p.division == Division::FBS && !ncaa::service_academy(p) && ncaa::aid(p, 2026) == Aid::Athletic
        })
        .unwrap();
    fin::open(&mut w);
    for j in [navy, other] {
        fin::open_year(&mut w, j, 2026);
    }
    let line = |w: &World, j: usize, l: usize| w.finance.college[j].budget.l[l];
    assert_eq!(line(&w, navy, fin::SCHOLARSHIPS), 0.0, "the government pays the cadets' way");
    assert_eq!(line(&w, navy, fin::REV_SHARE), 0.0, "the academies share no revenue");
    assert!(line(&w, other, fin::SCHOLARSHIPS) > 0.0);
    // The Ivy League's books carry no athletic aid either (need-based only).
    if let Some(ivy) = (0..w.programs.len()).find(|&j| w.programs[j].conference == "Ivy") {
        fin::open_year(&mut w, ivy, 2026);
        assert_eq!(line(&w, ivy, fin::SCHOLARSHIPS), 0.0);
    }
}

#[test]
fn an_academy_walk_on_cant_be_put_on_scholarship() {
    let mut w = empty();
    for age in [17, 16, 15] {
        w.add_class_aged(age);
    }
    let navy = find(&w, "Navy");
    w.start_career(&super::assignments::you(), Job::College(navy), 7);
    let err = fo::walk_ons::aid_room(&w, navy).unwrap_err();
    assert!(err.contains("midshipman"), "{err}");
    // A walk-on of his (a pro made into a Navy junior, as a world with no
    // history has no college players): no scholarship to give or settle.
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::Pro).expect("a pro to borrow");
    let class_of = w.year + 1 - 3;
    {
        let p = &mut w.people[i];
        p.stage = Stage::College;
        p.pro = None;
        p.class_of = class_of;
        p.college = Some(navy);
        p.walk_on = true;
    }
    w.rebuild_rosters();
    let id = w.people[i].player.id;
    let err = fo::walk_ons::award(&mut w, id).unwrap_err();
    assert!(err.contains("academy pays"), "{err}");
    assert!(w.people[i].walk_on, "still a walk-on: nothing was given");
    let words = fo::college::cut_words(&w, id).unwrap();
    assert!(words.contains("academy still pays his way"), "{words}");
    // His NIL desk makes no deals there.
    let err = fo::college::set_deal(&mut w, id, Some(10_000.0), None).unwrap_err();
    assert!(err.contains("service members"), "{err}");
}

/// The academy service years gap (agreed 2026-12-19): a recruit weighs the
/// five years of service an academy asks after the degree. The years cost
/// a boy who doesn't want that life and pull one called to it; the road to
/// the pros they close costs a boy by his stars, less while the rule of the
/// day lets graduates go on to play.
#[test]
fn recruits_weigh_the_service_years_after_an_academy() {
    use crate::world::recruiting::{service_call, service_cost};
    let mut w = empty();
    w.add_class_aged(17);
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).collect();
    assert!(kids.len() > 200, "a class to read");
    // The call: most boys aren't drawn to serve, about one in eight is.
    let calls: Vec<f64> = kids.iter().map(|&i| service_call(&w.people[i])).collect();
    let called = calls.iter().filter(|&&c| c > 0.5).count() as f64 / calls.len() as f64;
    assert!((0.06..0.22).contains(&called), "called {called:.3}");
    // For the class on the whole the years cost more than they pull.
    let cost = |i: usize, season: i32| {
        let p = &w.people[i];
        service_cost(p, &p.family.decider_wants, 0.0, season)
    };
    let mean = kids.iter().map(|&i| cost(i, 2027)).sum::<f64>() / kids.len() as f64;
    assert!(mean > 0.05, "mean cost {mean:.3}");
    // The same boy at four stars and at two: the pro road given up is his
    // stars' to lose, and it costs less while the door to the pros is open
    // (the 2019 memorandum's classes) than when two years come first.
    let i = kids[0];
    let mut p = w.people[i].clone();
    let wants = p.family.decider_wants;
    p.player.position = crate::positions::Position::WR;
    p.stars = 4;
    let four_shut = service_cost(&p, &wants, 0.0, 2024);
    let four_open = service_cost(&p, &wants, 0.0, 2021);
    p.stars = 2;
    let two_shut = service_cost(&p, &wants, 0.0, 2024);
    assert!(four_shut > two_shut + 0.1, "four {four_shut:.3} two {two_shut:.3}");
    assert!(four_shut > four_open + 0.1, "shut {four_shut:.3} open {four_open:.3}");
    assert!(ncaa::pro_door(2021) > ncaa::pro_door(2024) && ncaa::pro_door(2026) > ncaa::pro_door(2024));
    // The door is the draft's own rule as it stood on his signing day: the
    // more active years first, the less of the road he keeps (five through
    // 2004, two after); the class of 2016 signed before the May 2016
    // policy and the class of 2017 before its rescission.
    for season in 1996..2030 {
        let draft = ncaa::known_draft(season);
        if ncaa::reserve_places(draft).is_none() {
            let other = if ncaa::active_first(draft) == 2 { 2021 } else { 2010 };
            let (a, b) = (ncaa::active_first(draft), ncaa::active_first(ncaa::known_draft(other)));
            assert_eq!(a.cmp(&b).reverse(), ncaa::pro_door(season).same_cmp(&ncaa::pro_door(other)), "{season}");
        }
    }
    assert!(ncaa::pro_door(2003) < ncaa::pro_door(2010));
    assert_eq!(ncaa::pro_door(2016), ncaa::pro_door(2015));
    assert_eq!(ncaa::pro_door(2017), ncaa::pro_door(2021));
    assert_eq!(ncaa::pro_door(2018), ncaa::pro_door(2024));
    // The staff's words for the academy say what he owes.
    let navy = &w.programs[find(&w, "Navy")];
    assert!(ncaa::no_aid_words(navy, 2026).unwrap().contains("5 years of service"));
}

/// Only a boy who has applied can sign with an academy: a nomination, the
/// medical exam and the fitness test. Most boys with no call to serve never
/// start the file; most of those drawn to serve do. Every other school can
/// admit anyone.
#[test]
fn an_academy_admits_only_boys_who_apply() {
    use crate::world::recruiting::{academy_applicant, can_admit, service_call};
    let mut w = empty();
    w.add_class_aged(17);
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).collect();
    let share = |f: &dyn Fn(f64) -> bool| {
        let pick: Vec<usize> = kids.iter().copied().filter(|&i| f(service_call(&w.people[i]))).collect();
        pick.iter().filter(|&&i| academy_applicant(&w.people[i])).count() as f64 / pick.len().max(1) as f64
    };
    let cold = share(&|c| c < 0.1);
    let called = share(&|c| c > 0.5);
    let all = share(&|_| true);
    assert_eq!(cold, 0.0, "no call, no file");
    assert!(called > 0.75, "called {called:.3}");
    assert!((0.15..0.5).contains(&all), "all {all:.3}");
    let navy = &w.programs[find(&w, "Navy")];
    let other =
        w.programs.iter().find(|p| p.division == Division::FBS && !ncaa::service_academy(p) && p.plays(2026)).unwrap();
    for &i in &kids {
        let p = &w.people[i];
        assert_eq!(can_admit(navy, p), academy_applicant(p));
        assert!(can_admit(other, p));
    }
}

/// A new college player at `prog`, his own person in the world.
fn cadet(w: &mut World, prog: usize) -> usize {
    let mut p = w.people[0].clone();
    p.stage = Stage::College;
    p.college = Some(prog);
    p.pro = None;
    p.player.id = w.people.iter().map(|q| q.player.id).max().unwrap_or(0) + 1;
    w.people.push(p);
    w.people.len() - 1
}

/// The academy graduate's road to the pros by the rule of each draft: his
/// full five years through 2004, two years from 2005, straight in 2016 and
/// 2020-22, two again in 2023-24, and from 2025 the defense acts' reserve
/// route with three places an academy, then five.
#[test]
fn academy_graduates_serve_by_the_rule_of_their_draft() {
    assert_eq!(ncaa::active_first(2000), ncaa::SERVICE_YEARS);
    for y in [2005, 2010, 2017, 2019, 2023, 2024] {
        assert_eq!(ncaa::service_wait(y, 0), 2, "{y}");
    }
    for y in [2016, 2020, 2021, 2022] {
        assert_eq!(ncaa::service_wait(y, 9), 0, "{y}");
    }
    assert_eq!((ncaa::service_wait(2025, 2), ncaa::service_wait(2025, 3)), (0, 2));
    assert_eq!((ncaa::service_wait(2027, 4), ncaa::service_wait(2027, 5)), (0, 2));
}

/// No cadet leaves early for the draft: only a graduate is commissioned.
#[test]
fn academy_underclassmen_never_declare_early() {
    let mut w = empty();
    let navy = find(&w, "Navy");
    let i = cadet(&mut w, navy);
    let lean = crate::world::early_entry::lean(&w, &w.people[i], 1.0, w.year + 1);
    assert_eq!(lean.chance, 0.0);
}

/// A drafted academy graduate who served comes back to the club that held
/// his rights and signs his rookie deal there; the draft stays as it was,
/// and his deal's clock starts the year he signs.
#[test]
fn a_drafted_officer_signs_with_his_club_when_his_service_ends() {
    use crate::world::eligibility::{Away, AwayKind, Rights};
    let mut w = empty();
    let army = find(&w, "Army");
    let t = (0..w.clubs.len()).find(|&t| crate::world::franchise::active_in(&w, t, w.year)).unwrap();
    let i = cadet(&mut w, army);
    let year = w.year;
    let p = &mut w.people[i];
    p.stage = Stage::Away;
    let rights = Rights { club: t as u16, year: (year - 2) as i16, round: 4, pick: 120 };
    p.roads.away = Some(Away { kind: AwayKind::Service, until: year as i16, program: None, rights: Some(rights) });
    crate::world::eligibility::summer_roads(&mut w);
    let p = &w.people[i];
    assert_eq!(p.stage, Stage::Pro);
    let c = p.pro.as_ref().expect("a pro career");
    assert_eq!(c.team, Some(t));
    assert_eq!(c.draft, Some((year - 2, 4, 120, t)));
    assert_eq!(c.deal_from(), Some(year));
    assert!(w.clubs[t].roster.contains(&i));
    // One nobody drafted comes to the street if he is young enough.
    let j = cadet(&mut w, army);
    let q = &mut w.people[j];
    q.stage = Stage::Away;
    q.player.age = 24;
    q.player.history.clear();
    q.roads.away = Some(Away { kind: AwayKind::Service, until: year as i16, program: None, rights: None });
    crate::world::eligibility::summer_roads(&mut w);
    let q = &w.people[j];
    assert_eq!(q.stage, Stage::Pro);
    assert!(q.pro.as_ref().is_some_and(|c| c.team.is_none()));
}

/// A club takes points off an academy graduate's value for each year he
/// would serve, and the reserve places go in pick order.
#[test]
fn reserve_places_go_in_pick_order() {
    let mut w = empty();
    let navy = find(&w, "Navy");
    let men: Vec<usize> = (0..6).map(|_| cadet(&mut w, navy)).collect();
    let last = men[5];
    let years = crate::world::ncaa::service_years(&w, men[..5].iter().copied(), last, 2027);
    assert_eq!(years, 2, "the sixth Navy man in 2027 serves first");
    let years = crate::world::ncaa::service_years(&w, men[..4].iter().copied(), last, 2027);
    assert_eq!(years, 0, "the fifth takes the last place");
    let ohio = find(&w, "Ohio State");
    let other = cadet(&mut w, ohio);
    assert_eq!(crate::world::ncaa::service_years(&w, men.iter().copied(), other, 2024), 0);
}

/// A cadet takes on his service obligation with his third year
/// (`ncaa::service_owed`): no transfer window takes him from then on,
/// however much he wants to go, while a second-year may still leave.
/// Before 2026-12-21 the portal drew about 19 cadets a year from each
/// academy, juniors and seniors among them.
#[test]
fn a_cadet_who_owes_his_service_stays_out_of_the_portal() {
    let mut w = crate::tests::legacy::seat("college");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    assert!(ncaa::service_academy(&w.programs[mine]), "the college seat is an academy");
    w.add_class_aged(19);
    let year = w.year;
    let pool: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(3).collect();
    // His year at the academy in the season the winter window follows.
    for (&i, at) in pool.iter().zip([2, 3, 4]) {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(mine);
        q.class_of = year + 1 - at;
        q.college_seasons = at as u32;
        q.last_role = Some(crate::player::PlayingTime::Backup);
        q.cal.lean = 5.0;
        w.programs[mine].roster.push(i);
    }
    assert!(!ncaa::service_owed(&w.programs[mine], &w.people[pool[0]], year));
    assert!(ncaa::service_owed(&w.programs[mine], &w.people[pool[1]], year));
    let close = w.today.add(15);
    crate::world::recruiting::portal_open(&mut w, crate::world::clock::PortalWindow::Winter, close);
    let going = |w: &World, i: usize| {
        let id = w.people[i].player.id;
        w.people[i].cal.portal.is_some() || w.portal_intents.iter().any(|t| t.is(id))
    };
    assert!(going(&w, pool[0]), "a second-year may still leave owing nothing");
    assert!(!going(&w, pool[1]), "a third-year owes his service");
    assert!(!going(&w, pool[2]), "so does a fourth-year");
}

/// A cadet's leaving in his first two years is one decision with two roads
/// (`season::academy_leave`): what the portal's windows drew him at this
/// cycle comes out of the academy's total, so the two together give the
/// total once. Before 2026-12-21 the portal drew on top of a total sized on
/// real rosters with every reason to go already in it.
#[test]
fn a_cadets_portal_draw_comes_out_of_the_academys_leaving() {
    use crate::world::season::academy_leave;
    let mut w = empty();
    let army = find(&w, "Army");
    let i = cadet(&mut w, army);
    let year = w.year;
    w.people[i].class_of = year - 1;
    let p = &w.people[i];
    let total = academy_leave(p, year, 0.0, 2.35);
    assert!(total > 0.0 && total < 1.0, "a plebe year's total {total}");
    for lean in [0.01, 0.03, 0.06] {
        let portal = lean * 2.35;
        let here = academy_leave(p, year, lean, 2.35);
        let both = 1.0 - (1.0 - portal) * (1.0 - here);
        assert!((both - total).abs() < 1e-9, "lean {lean}: the portal and fall camp give {both}, the total {total}");
    }
    assert_eq!(academy_leave(p, year, 1.0, 2.35), 0.0, "a portal draw past his total leaves nothing at camp");
    // His third fall camp is his last free day; after it he owes his service.
    w.people[i].class_of = year - 3;
    assert_eq!(academy_leave(&w.people[i], year, 0.0, 2.35), 0.0);
}

/// An academy's class plan reads its plebes and sophomores as leaving by
/// the academy's own total, every road in (`season::academy_total`), so the
/// class it signs refills what fall camp takes, and a man who owes his
/// service reads as back. Before 2026-12-22 the plan read a cadet as a
/// scholarship player's portal risk by role (a redshirt plebe as none).
#[test]
fn an_academys_class_plan_counts_the_cadets_who_resign() {
    use crate::world::season::academy_total;
    let mut w = crate::tests::legacy::seat("college");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    assert!(ncaa::service_academy(&w.programs[mine]), "the college seat is an academy");
    w.add_class_aged(19);
    let sign_year = fo::college::next_class(&w);
    // The first fall camp before the class's fall: today's while the
    // season before it is still ahead.
    let first = if w.today <= w.dates.fall_camp && sign_year > w.year { sign_year - 1 } else { sign_year };
    let pool: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(3).collect();
    // A plebe at that camp's eve, a sophomore and a junior who owes his
    // service there.
    for (&i, years_in) in pool.iter().zip([1, 2, 3]) {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(mine);
        q.walk_on = false;
        q.class_of = first - years_in;
        q.college_seasons = 0;
        q.redshirt_used = false;
        q.last_role = Some(crate::player::PlayingTime::Redshirt);
        crate::world::eligibility::mark_cadet(&mut w.people[i], &w.programs);
        w.programs[mine].roster.push(i);
    }
    let back: std::collections::HashMap<u32, f64> =
        crate::world::recruiting::class_chances(&w, mine).into_iter().collect();
    let read = |i: usize| back[&w.people[i].player.id];
    let (plebe, soph, junior) = (pool[0], pool[1], pool[2]);
    let camps = |i: usize| (first..=sign_year).map(|s| 1.0 - academy_total(&w.people[i], s)).product::<f64>();
    assert!(academy_total(&w.people[plebe], first) > 0.05, "a plebe may resign after his first year");
    assert!((read(plebe) - camps(plebe)).abs() < 1e-9, "the plebe back {} against {}", read(plebe), camps(plebe));
    assert!((read(soph) - camps(soph)).abs() < 1e-9, "the sophomore back {} against {}", read(soph), camps(soph));
    assert!(read(plebe) < 0.95, "a redshirt plebe is not read as sure to be back");
    // A junior owes his service and declares no early draft: he is back for
    // his fourth year, and graduates after it.
    let stays = if first == sign_year { 1.0 } else { 0.0 };
    assert!((read(junior) - stays).abs() < 1e-9, "the junior back {} against {stays}", read(junior));
}

/// A cadet graduates in four years: his academy's clock ends with his
/// fourth fall, so five years to play five (2026) gives an academy senior
/// no fifth season, and a redshirt year under the old rules doesn't
/// either. A scholarship player of the same class plays on; a cadet who
/// left for another school plays on that school's clock; a file from
/// before the field marks the academy's roster when it loads.
#[test]
fn a_cadet_graduates_after_four_years() {
    use crate::world::eligibility as el;
    let mut w = empty();
    let army = find(&w, "Army");
    let other = (0..w.programs.len())
        .find(|&j| w.programs[j].division == Division::FBS && !ncaa::service_academy(&w.programs[j]))
        .expect("a scholarship school");
    let senior = |w: &mut World, prog: usize, class_of: i32| {
        let i = cadet(w, prog);
        let p = &mut w.people[i];
        p.class_of = class_of;
        p.roads = Default::default();
        p.college_seasons = 3;
        p.redshirt_used = false;
        p.cal.count_pending = true;
        i
    };
    // Five in five: his fourth fall at Army is his last.
    let c = senior(&mut w, army, 2023);
    // A file from before the field: unmarked until it loads.
    assert!(!el::cadet(&w.people[c]));
    assert_eq!(el::seasons_after(&w.people[c], Division::FBS, 2026), 1, "unmarked, the old read");
    el::mark_cadets(&mut w);
    let p = &w.people[c];
    assert!(el::cadet(p));
    assert_eq!(el::clock_last(p), 2026);
    assert_eq!(el::seasons_left(p, Division::FBS, 2026), 1);
    assert_eq!(el::seasons_after(p, Division::FBS, 2026), 0);
    assert!(el::exhausted_after(p, Division::FBS, 2026));
    // The same class at a scholarship school has his fifth season.
    let s = senior(&mut w, other, 2023);
    el::mark_cadets(&mut w);
    assert!(!el::cadet(&w.people[s]));
    assert_eq!(el::seasons_after(&w.people[s], Division::FBS, 2026), 1);
    // Under the old rules a cadet's redshirt year doesn't keep him past
    // his fourth year either, nor does the 2020 season's year.
    let r = senior(&mut w, army, 2018);
    w.people[r].college_seasons = 2;
    w.people[r].redshirt_used = true;
    w.people[r].roads.covid = true;
    el::mark_cadets(&mut w);
    let p = &w.people[r];
    assert!(el::exhausted_after(p, Division::FBS, 2021));
    assert!(!el::on_covid_year(p, Division::FBS, 2020));
    // A plebe who left for another school before his obligation plays on
    // that school's five-year clock.
    let gone = senior(&mut w, army, 2025);
    el::mark_cadets(&mut w);
    w.people[gone].college = Some(other);
    assert!(!el::cadet(&w.people[gone]));
    assert_eq!(el::clock_last(&w.people[gone]), 2029);
}
