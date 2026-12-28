//! AI staffs on every national channel (national recruiting NR15,
//! `world/ground/channels.rs`): their map reads talent and pull, their
//! satellite camps keep the seat's rule book, a kid's camps follow who
//! wants him and where he lives, and his people's word reaches the staffs
//! they know.

use super::ground_circuit::man;
use crate::calendar::{Date, Weekday};
use crate::same::Same;
use crate::world::coach::Group;
use crate::world::data::Division;
use crate::world::former::Life;
use crate::world::ground::standing::{self, Level};
use crate::world::ground::{Holder, Who, ai, areas, channels, people, week::road};
use crate::world::scouting::camp::June;
use crate::world::scouting::{reach, satellite};
use crate::world::times::At;
use crate::world::{Stage, World};

/// The tiny college seat with three high school classes of its own, a few
/// of each rated, so the areas have talent.
fn seat() -> (World, usize) {
    let mut w = super::legacy::seat("college");
    let prog = w.seat.and_then(|s| s.program).unwrap();
    for age in [17, 17, 16, 15] {
        w.add_class_aged(age);
    }
    for (k, p) in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool).enumerate() {
        p.stars = [0, 2, 3, 0, 4, 2, 0, 3, 5, 0][k % 10];
    }
    (w, prog)
}

fn big(w: &World, j: usize) -> bool {
    matches!(w.programs[j].division, Division::FBS | Division::FCS)
}

#[test]
fn a_staffs_map_has_its_own_ground_and_the_flights_its_money_pays_for() {
    let (mut w, prog) = seat();
    ai::plan(&mut w);
    let mut far = 0;
    for j in (0..w.programs.len()).filter(|&j| ai::ai_program(&w, j)) {
        let beats = ai::beats_of(&w, j);
        if beats.is_empty() {
            continue;
        }
        let campus = areas::campus(&w, j);
        let own = areas::area_for(w.programs[j].state, "", campus);
        let on: std::collections::BTreeSet<u16> = beats.iter().flat_map(|b| b.areas.iter().copied()).collect();
        assert!(on.contains(&own), "{} works its own area", w.programs[j].real_name);
        let flown = on.iter().filter(|&&a| a != own && areas::trip_to_area(&w, j, a).flight()).count();
        assert!(flown <= road::purse(&w, j, &[]).flights as usize, "flights cost money");
        far += flown;
        for &(p, h) in ai::stops_of(&w, j) {
            assert_eq!(p as usize, j);
            assert!(!on.contains(&w.high_schools[h as usize].ground_area), "a stop is off the map");
        }
    }
    assert!(far > 0, "someone flies");
    assert!(ai::beats_of(&w, prog).is_empty(), "your map is yours");
}

#[test]
fn satellite_camps_keep_the_rule_book_and_share_a_hosts_day() {
    let (mut w, prog) = seat();
    let season = w.dates.season;
    ai::plan(&mut w);
    w.today = Date::ymd(season, 5, 1);
    channels::day(&mut w, Date::ymd(season, 5, 1));
    let sats = w.ground.ai.satellites.clone();
    assert!(!sats.is_empty(), "somebody works one");
    for s in &sats {
        let j = s.prog as usize;
        assert!(big(&w, j) && j != prog, "Division I's AI staffs");
        assert!(satellite::rule(season, &w.programs[j].conference).away);
        assert!(matches!(s.date.weekday(), Weekday::Tue | Weekday::Wed | Weekday::Thu));
        assert_eq!(s.date, channels::host_day(&w, s.host as usize, season), "the host's one day");
        assert!(s.groups != 0 && (1..=satellite::MEN as u8).contains(&s.men));
        let mine: Vec<_> = sats.iter().filter(|x| x.prog == s.prog).collect();
        assert!(mine.len() <= satellite::MOST);
        assert!(mine.iter().filter(|x| x.date == s.date).count() == 1, "one camp a day");
    }
    // The same May plans the same camps.
    w.ground.ai.satellites.clear();
    channels::day(&mut w, Date::ymd(season, 5, 1));
    assert_eq!(w.ground.ai.satellites, sats);
    // Before the 2016 opening the SEC and the ACC stay home, and few others
    // go.
    assert!(!satellite::rule(2012, "SEC").away && channels::habit(2012) < channels::habit(2015));
    assert_eq!(channels::habit(2016), 1.0);
}

#[test]
fn the_men_at_a_satellite_camp_know_the_kids_they_coached() {
    let (mut w, _) = seat();
    let season = w.dates.season;
    let i = w.people.iter().position(|p| p.stage == Stage::HighSchool && !p.player.position.is_specialist()).unwrap();
    let hosts: Vec<usize> = (0..w.programs.len()).filter(|&j| big(&w, j)).take(3).collect();
    let (host, his, other) = (hosts[0], hosts[1], hosts[2]);
    let g = Group::of(w.people[i].player.position) as usize;
    let d = Date::ymd(season, 6, 10);
    let sat = |prog: usize, groups: u16| channels::Satellite {
        host: host as u32,
        date: d,
        prog: prog as u32,
        area: 0,
        groups,
        men: 1,
    };
    w.ground.ai.satellites = vec![sat(his, 1 << g), sat(other, !(1 << g))];
    w.ground.ai.satellites.sort_unstable();
    crate::world::times::satellite_camp(&mut w, i, host, d);
    let mut want = vec![host as u16, his as u16];
    want.sort_unstable();
    assert_eq!(channels::camped(&w, &w.people[i], d.add(100)), want, "the host and the man in his group");
    assert!(channels::camped(&w, &w.people[i], d.add(ai::LIST_DAYS + 1)).is_empty(), "last year's camp is cold");
    let heard = channels::Heard::read(&w, d.add(100));
    assert_eq!(heard.of(&w, i), want);
}

#[test]
fn a_kid_camps_where_he_is_wanted_and_near_home() {
    let (mut w, prog) = seat();
    let i = w.people.iter().position(|p| p.stage == Stage::HighSchool && p.hs < w.high_schools.len()).unwrap();
    w.people[i].cal.offers.clear();
    w.people[i].cal.early_offers.clear();
    w.people[i].stars = 0;
    w.people[i].bg.money = 0.0;
    let june = June::read(&w, Some(prog));
    let picks = |w: &World| -> Vec<usize> {
        (0..400).filter_map(|k| june.pick(w, &w.people[i], 0.5, (k as f64 + 0.5) / 400.0)).collect()
    };
    let miles =
        |w: &World, j: usize| crate::world::recruiting::home_miles(&w.high_schools, &w.people[i], &w.programs[j]);
    let at_home = picks(&w);
    assert!(!at_home.is_empty());
    assert!(!at_home.contains(&prog), "your camp's crowd is yours");
    assert!(at_home.iter().all(|&j| big(&w, j)));
    assert!(at_home.iter().all(|&j| miles(&w, j) < 600.0), "no money, no flight");
    // An offer from a school a drive away is the camp he goes to most.
    let near = *at_home.iter().min_by(|&&a, &&b| miles(&w, a).same_cmp(&miles(&w, b))).unwrap();
    let count = |v: &[usize]| v.iter().filter(|&&j| j == near).count() as f64 / v.len() as f64;
    let before = count(&at_home);
    w.people[i].cal.offers.push(near);
    let after = count(&picks(&w));
    assert!(after >= before && after > 0.5, "wanted there: {before:.2} to {after:.2}");
}

#[test]
fn an_old_player_who_coaches_high_school_calls_his_college_coach() {
    let (mut w, prog) = seat();
    let season = w.dates.season;
    let rival = (0..w.programs.len()).find(|&j| j != prog && big(&w, j) && w.programs[j].head_coach.is_some()).unwrap();
    let hc = w.programs[rival].head_coach.unwrap();
    let h = (0..w.high_schools.len()).find(|&h| people::head_coach_of(&w, h).is_some()).unwrap();
    let Some(Who::Coach(c)) = people::head_coach_of(&w, h) else { unreachable!() };
    let id = w.formers.list.last().map_or(9_000_000, |f| f.id + 1);
    man(&mut w, prog, h, id, Life::Camp);
    let f = w.formers.get_mut(id).unwrap();
    f.coach = Some(c);
    f.coached_by = vec![hc as u32];
    let d = Date::ymd(season, 9, 1);
    w.today = d;
    channels::day(&mut w, d);
    let t = *w.ground.ai.get(Who::Coach(c), Holder::Coach(hc as u32)).expect("he called");
    assert!(Level::of(t.points) >= Level::Trusted && t.points >= standing::TREE, "he trusts him: {}", t.points);
    assert_eq!(t.last, d);
    // So the staff's board hears about his kids, whatever their stars.
    let ix = ai::index(&w);
    let (pts, last) = ix.get(rival, h).unwrap();
    assert!(ai::told(pts, Some(last), false, d));
}

#[test]
fn a_trainers_sheet_goes_to_the_staffs_he_played_for() {
    let (mut w, prog) = seat();
    let rivals: Vec<usize> = (0..w.programs.len()).filter(|&j| j != prog && big(&w, j)).take(2).collect();
    let i = w.people.iter().position(|p| p.stage == Stage::HighSchool && p.stars >= 2).unwrap();
    let h = w.people[i].hs;
    let id = w.formers.list.last().map_or(9_000_000, |f| f.id + 1);
    man(&mut w, prog, h, id, Life::Trainer);
    // The only trainer in the kid's state.
    let st = w.high_schools[h].state;
    for f in w.formers.list.iter_mut().filter(|f| f.life == Life::Trainer && f.id != id) {
        f.area = if st == 0 { 1 } else { 0 };
    }
    let f = w.formers.get_mut(id).unwrap();
    f.colleges = vec![(rivals[0] as u16, 2005, 2008)];
    // His sheet holds his best twenty; make the kid one of them.
    w.people[i].stars = 5;
    let heard = channels::Heard::read(&w, w.today).of(&w, i);
    assert!(heard.contains(&(rivals[0] as u16)), "his old college gets the sheet");
}

#[test]
fn a_kids_film_goes_to_the_schools_he_picks_and_adds_up() {
    let (w, _) = seat();
    let season = w.dates.season;
    let shares = reach::Shares::read(&w);
    let i = w.people.iter().position(|p| p.stage == Stage::HighSchool).unwrap();
    let p = &w.people[i];
    let june = reach::written(p, 0.05, season, Date::ymd(season, 6, 15));
    let fall = reach::written(p, 0.05, season, Date::ymd(season, 11, 15));
    let far_down = reach::written(p, 0.9, season, Date::ymd(season, 11, 15));
    let mut some = 0;
    for (j, q) in w.programs.iter().enumerate().filter(|x| big(&w, x.0) && x.1.plays(w.year)) {
        let at = |x: &reach::Written| shares.chance(j, 7, x.level(q.division), x.dream());
        assert!((0.0..=1.0).contains(&at(&fall)));
        assert!(at(&fall) >= at(&june), "more schools by the fall");
        assert_eq!(at(&far_down), 0.0, "a kid with no film to send doesn't");
        some += usize::from(at(&fall) > 0.0);
    }
    assert!(some > 0);
}

#[test]
fn camp_times_are_kept_at_the_host() {
    let (mut w, _) = seat();
    let season = w.dates.season;
    // Every kid wants camps, so a tiny world's day has some.
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool) {
        p.visibility = 1.0;
        p.bg.money = 1.0;
        p.stars = 5;
    }
    for k in 0..20 {
        let d = Date::ymd(season, 6, 1).add(k);
        w.today = d;
        crate::world::times::day(&mut w, d);
    }
    let hosts: Vec<usize> = w
        .times
        .by_id
        .values()
        .flatten()
        .filter_map(|t| if let At::Camp(h) = t.at { Some(h as usize) } else { None })
        .collect();
    assert!(!hosts.is_empty());
    assert!(hosts.iter().all(|&h| big(&w, h) || w.ground.ai.satellites.iter().any(|s| s.host as usize == h)));
}
