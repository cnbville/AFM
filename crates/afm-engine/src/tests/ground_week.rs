//! Ground lane G3: your week (`world/ground/week/`): the beat, the
//! coordinator's plan, road days by the rule book, trips on the week's
//! money, your calls and the calls back, the night calls, the ledger, the
//! May list and the week off.

use crate::calendar::{Date, Moment, Weekday};
use crate::world::ground::areas;
use crate::world::ground::people::{self, Who};
use crate::world::ground::standing;
use crate::world::ground::week::{self, DoneKind, beat, phone, plan, road};
use crate::world::scouting::readers::COACH;
use crate::world::scouting::{Kind, dept};
use crate::world::{Stage, World};

/// The tiny college seat with recruits: pros made into high school juniors
/// and seniors at the schools of one state (the one with the most coached
/// schools), with homes there.
fn college() -> (World, usize, usize) {
    let mut w = super::legacy::seat("college");
    let prog = w.seat.and_then(|s| s.program).unwrap();
    let mut by_state = vec![0usize; 51];
    for h in &w.high_schools {
        if h.coach.is_some() {
            by_state[h.state.min(50)] += 1;
        }
    }
    let st = (0..51).max_by_key(|&s| (by_state[s], std::cmp::Reverse(s))).unwrap();
    let schools: Vec<usize> = (0..w.high_schools.len())
        .filter(|&h| w.high_schools[h].state == st && w.high_schools[h].coach.is_some())
        .collect();
    assert!(!schools.is_empty(), "a state with coached schools");
    let season = w.dates.season;
    for (k, p) in w.people.iter_mut().filter(|p| p.stage == Stage::Pro).take(240).enumerate() {
        p.stage = Stage::HighSchool;
        p.pro = None;
        p.class_of = season + 1 + (k % 2) as i32;
        p.player.age = 17;
        p.hs = schools[k % schools.len()];
        p.home_state = st;
        p.stars = [2, 3, 3, 4][k % 4];
    }
    (w, prog, st)
}

/// Plays your seat's day the way the clock does for Ground: the week first,
/// then the department's work.
fn run(w: &mut World, from: Date, days: i32) {
    for k in 0..days {
        let d = from.add(k);
        w.today = d;
        w.played = 0;
        week::day(w, d);
        dept::day(w, d);
    }
}

/// The first Monday of the spring road.
fn spring_monday(w: &World) -> Date {
    let prog = w.seat_college().expect("a college seat");
    let (a, _) = beat::spring_road(w, prog, w.dates.season).expect("a spring road");
    a.on_or_after(Weekday::Mon)
}

/// Sets the clock to a local minute of today.
fn at(w: &mut World, minute: u16) {
    let e = w.seat_zone().to_eastern(Moment::at(w.today, minute / 60, minute % 60));
    let (day, m) = crate::calendar::zone::world_day(e);
    assert_eq!(day, w.today);
    w.played = m + 1;
}

#[test]
fn every_week_has_its_beat_from_the_years_calendar() {
    let (mut w, _, _) = college();
    let first = Date::ymd(2026, 1, 1).on_or_before(Weekday::Mon);
    let weeks: Vec<beat::Beat> = (0..35).map(|k| beat::beat(&w, first.add(7 * k))).collect();
    assert_eq!(weeks[0].week, 1);
    assert_eq!(weeks[34].week, 35);
    assert!(weeks.iter().all(|b| !b.beat.is_empty() && !b.stake.is_empty()), "no week is empty");
    // Week 16, 2026: the road opens Wednesday the 15th, the spring game is
    // Saturday the 18th (months.md's sheet).
    let w16 = &weeks[15];
    assert_eq!(w16.monday, Date::ymd(2026, 4, 13));
    assert_eq!(w16.line(), "Week 16: the road opens Wednesday, the spring game is Saturday.");
    assert_eq!(w16.period, "Contact from 15 Apr");
    // Signing day is week 6's beat, the May list week 22's.
    assert!(weeks[5].beat.starts_with("Signing day is Wednesday"), "{}", weeks[5].beat);
    assert!(weeks[5].on.iter().any(|x| x.0 == Date::ymd(2026, 2, 4)));
    assert!(weeks[21].on.iter().any(|x| x.1 == "The May list" && x.0 == Date::ymd(2026, 5, 26)));
    assert!(weeks[23].beat.contains("camp"), "{}", weeks[23].beat);
    // January is the portal's; it is the takeover's too only while you take
    // over (the played year, 24 December 2026).
    assert!(weeks[0].beat.starts_with("The portal comes first: it closes"), "a settled coach: {}", weeks[0].beat);
    w.folk.mine.since = Some(Date::ymd(2026, 1, 1));
    w.folk.takeover = Some(crate::world::folk::takeover::Takeover { rush: true, ..Default::default() });
    let taking = beat::beat(&w, first).beat;
    assert!(taking.starts_with("Ground waits"), "the takeover's weeks: {taking}");
    // 2027 follows its own calendar: the January window is ten days.
    let b27 = beat::beat(&w, Date::ymd(2027, 1, 4));
    assert!(b27.on.iter().any(|x| x.1 == "The portal opens" && x.0 == Date::ymd(2027, 1, 4)), "{:?}", b27.on);
}

#[test]
fn the_coordinator_drafts_the_spring_road_and_the_days_come_off_the_140() {
    let (mut w, prog, _) = college();
    let mon = spring_monday(&w);
    run(&mut w, mon, 1);
    let roads = w.ground.week.roads.clone();
    assert!(!roads.is_empty(), "men out in the spring");
    let hc = w.programs[prog].head_coach.unwrap() as u32;
    assert!(roads.iter().all(|r| r.man != hc), "the FBS head coach stays off the spring road");
    assert!(roads.iter().all(|r| r.days & 1 == 0), "Monday is the meeting");
    assert!(roads.iter().all(|r| !r.why.is_empty()));
    let letter = plan::letter_for(&w, mon).expect("the Monday letter").clone();
    assert!(letter[0].starts_with(&format!("Week {}:", beat::week_number(mon))), "{letter:?}");
    assert!(letter.iter().any(|l| l.contains("road days left this spring")), "{letter:?}");
    assert!(letter.iter().any(|l| l.starts_with("The plan:")), "{letter:?}");
    // Every plan says which goal it serves, read off the scoreboard (J14, 7.2).
    assert!(letter.iter().any(|l| l.starts_with("Serves:")), "{letter:?}");
    // The week plays: every man-day out is one of the 140.
    let before = w.scouting.dept.eval_days.2;
    run(&mut w, mon.add(1), 6);
    let used = w.scouting.dept.eval_days.2 - before;
    let planned: u32 = roads.iter().map(|r| r.days.count_ones()).sum();
    assert!(used > 0 && used as u32 <= planned, "{used} days used of {planned} planned");
    // Each man's looks are at schools in his area, on his days.
    for r in &roads {
        let code = COACH + r.man;
        for (id, v) in &w.scouting.dept.looks {
            for l in
                v.iter().filter(|l| l.who == code && l.kind == Kind::Practice && l.date > mon && l.date < mon.add(7))
            {
                let i = crate::world::scouting::place(&w, *id).unwrap();
                assert_eq!(w.high_schools[w.people[i].hs].ground_area, r.area, "his area");
                assert!(r.days & (1 << mon.days_to(l.date)) != 0, "on his days");
            }
        }
    }
    // He calls in that night from the road, 7 to 10 PM.
    let nights: Vec<_> = w.ground.week.log.iter().filter(|x| x.kind == DoneKind::NightCall).collect();
    assert_eq!(nights.len(), used as usize, "one night call a man a day out");
    assert!(nights.iter().all(|x| (19 * 60..22 * 60).contains(&x.minute) && x.text.contains('"')));
    // The morning map reads who moved overnight.
    run(&mut w, mon.add(7), 1);
    assert_eq!(w.ground.week.overnight_day, Some(mon.add(7)));
    let next = plan::letter_for(&w, mon.add(7)).unwrap();
    assert!(next.iter().any(|l| l.starts_with("Last week bought:")), "{next:?}");
}

#[test]
fn you_spend_the_days_yourself_inside_the_rules() {
    let (mut w, prog, st) = college();
    let mon = spring_monday(&w);
    w.today = mon;
    week::day(&mut w, mon);
    let men = road::men(&w, prog);
    let hc = w.programs[prog].head_coach.unwrap();
    let a = men.iter().copied().find(|&m| m != hc).unwrap();
    let area = *areas::in_state(st)
        .iter()
        .max_by_key(|&&x| w.high_schools.iter().filter(|h| h.ground_area == x && h.coach.is_some()).count())
        .unwrap();
    let said = plan::set_road(&mut w, a as u32, area, &[1, 2]).expect("Tuesday and Wednesday");
    assert!(said.contains(areas::area(area).name), "{said}");
    assert!(plan::set_road(&mut w, hc as u32, area, &[2]).unwrap_err().contains("FBS head coach"));
    assert!(plan::set_road(&mut w, a as u32, area, &[5]).is_err(), "no school visits on a Saturday");
    // No more men out at once than the rules allow.
    let cap = dept::off_campus_recruiters(&w.programs[prog], mon).unwrap() as usize;
    let out = w.ground.week.roads.iter().filter(|r| r.days & (1 << 2) != 0).count();
    assert!(out <= cap);
    run(&mut w, mon.add(1), 2);
    let code = COACH + a as u32;
    let mine: Vec<u32> = w
        .scouting
        .dept
        .looks
        .iter()
        .filter(|(_, v)| v.iter().any(|l| l.who == code && l.kind == Kind::Practice && l.date > mon))
        .map(|(&id, _)| id)
        .collect();
    assert!(!mine.is_empty(), "he went where you sent him");
    for id in mine {
        let i = crate::world::scouting::place(&w, id).unwrap();
        assert_eq!(w.high_schools[w.people[i].hs].ground_area, area);
    }
    assert!(plan::clear_road(&mut w, a as u32).is_ok());
}

#[test]
fn a_flight_comes_out_of_the_weeks_money() {
    let (mut w, prog, _) = college();
    let mon = spring_monday(&w);
    w.today = mon;
    week::day(&mut w, mon);
    w.ground.week.roads.clear();
    let far =
        (0..areas::table().len() as u16).find(|&a| areas::trip_to_area(&w, prog, a).flight()).expect("a far area");
    let p = road::purse(&w, prog, &[]);
    let hc = w.programs[prog].head_coach.unwrap();
    let men: Vec<usize> = road::men(&w, prog).into_iter().filter(|&m| m != hc).collect();
    let mut flown = 0;
    for &m in &men {
        match plan::set_road(&mut w, m as u32, far, &[1, 2]) {
            Ok(_) => flown += 1,
            Err(e) => {
                assert!(e.contains("this week's money covers"), "{e}");
                break;
            }
        }
    }
    assert_eq!(flown as u32, p.flights.min(men.len() as u32), "as many flights as the money covers");
    assert!(w.ground.week.roads.iter().all(|r| r.flight));
    assert!(
        road::trip_cost(areas::Trip::Fly { miles: 900.0, hours: 4.5 }, 2)
            > road::trip_cost(areas::Trip::Drive { miles: 100.0, hours: 1.8 }, 2)
    );
}

#[test]
fn your_call_counts_by_your_name_and_a_message_waits_for_his_hour() {
    let (mut w, prog, _) = college();
    let mon = spring_monday(&w);
    run(&mut w, mon, 1);
    let you = w.career.as_ref().unwrap().coach;
    // A coach whose school has a kid on your board.
    let h = w.people.iter().find(|p| p.stage == Stage::HighSchool && p.stars >= 3).map(|p| p.hs).unwrap();
    let who = people::head_coach_of(&w, h).unwrap();
    let hour = people::makeup(&w, who).hour;
    // Before school he can't come to the phone: you leave a message.
    at(&mut w, 7 * 60);
    let c = phone::call(&mut w, who).unwrap();
    assert_eq!(c.reached, phone::Reached::Not);
    let said = c.said;
    assert!(said.contains("left a message") && said.contains(&phone::clock(hour)), "{said}");
    let cb = w.ground.week.phone.last().cloned().unwrap();
    assert!(cb.matters && cb.state == 0 && cb.date == mon && cb.minute == hour);
    // It shows on the in-flight list and stops the day at his minute.
    assert!(
        phone::in_flight(&w).iter().any(|f| f.what.contains("calling back") && f.lands.contains("planning period"))
    );
    assert!(w.live_moments(mon).iter().any(|m| m.what.starts_with("Call:")), "a live moment");
    assert!(phone::take(&mut w, cb.id).is_err(), "not before he calls");
    at(&mut w, hour);
    let before = standing::points(&w, who, crate::world::ground::Holder::Coach(you as u32));
    phone::take(&mut w, cb.id).unwrap();
    let after = standing::points(&w, who, crate::world::ground::Holder::Coach(you as u32));
    assert!(after > before, "your call counts: {before} to {after}");
    // Two calls on the ledger, out of the week's free hours, the same ones
    // film uses.
    let t = crate::world::scouting::film::time::used(&w) - crate::world::scouting::film::time::film_used(&w);
    assert!((t - 0.5).abs() < 1e-4, "{t}");
    // A message nobody answers: a coach who barely knows you doesn't call again.
    let h2 = w.people.iter().filter(|p| p.stage == Stage::HighSchool && p.stars >= 3).map(|p| p.hs).find(|&x| x != h);
    if let Some(h2) = h2
        && let Some(who2) = people::head_coach_of(&w, h2)
        && standing::level(&w, prog, who2) < standing::Level::Trusted
    {
        at(&mut w, 7 * 60);
        phone::call(&mut w, who2).unwrap();
        run(&mut w, mon.add(1), 1);
        assert!(
            w.ground.week.log.iter().any(|x| x.kind == DoneKind::Missed && x.who == Some(who2) && x.date == mon),
            "the next morning knows yesterday's missed call"
        );
    }
}

/// A head coach's call back is taken while he's on the line and plays as
/// the talk you'd have had if he'd picked up; a second message while his
/// hour is ahead is refused, and calling him while he's on the line is
/// taking his call.
#[test]
fn a_call_back_is_taken_on_the_line_and_plays_as_a_talk() {
    use crate::world::folk::scene as fscene;
    use crate::world::ground::scenes;
    let (mut w, prog, _) = college();
    let mon = spring_monday(&w);
    run(&mut w, mon, 1);
    let schools: Vec<usize> =
        w.people.iter().filter(|p| p.stage == Stage::HighSchool && p.stars >= 3).map(|p| p.hs).collect();
    let who = people::head_coach_of(&w, schools[0]).unwrap();
    let hour = people::makeup(&w, who).hour;
    at(&mut w, 7 * 60);
    phone::call(&mut w, who).unwrap();
    let cb = phone::waiting(&w)[0].clone();
    assert_eq!(phone::line(&w, &cb), phone::Line::Ahead);
    let e = phone::call(&mut w, who).unwrap_err();
    assert!(e.contains("he calls back today at"), "{e}");
    assert_eq!(phone::waiting(&w).len(), 1, "one message, one call back");
    assert!(scenes::take_call(&mut w, cb.id).is_err(), "not before he calls");
    // An hour on he has hung up; at his hour he's on the line.
    at(&mut w, hour + phone::WAITS as u16 + 1);
    assert_eq!(phone::line(&w, &cb), phone::Line::Gone);
    at(&mut w, hour);
    assert_eq!(phone::line(&w, &cb), phone::Line::On);
    assert!(!phone::tries_again(&w, prog, &cb), "he barely knows you");
    let (said, id) = scenes::take_call(&mut w, cb.id).unwrap();
    assert!(said.contains("called back and you took it"), "{said}");
    assert!(phone::waiting(&w).is_empty());
    let s = fscene::open(&mut w, id.expect("a head coach's call is a talk")).unwrap();
    assert_eq!(scenes::kind_of(&s), Some(scenes::Kind::CoachCall));
    assert!(s.lines[0].text.contains("calling you back"), "{}", s.lines[0].text);
    assert!(!s.done && s.picks.iter().any(|p| p.label == "Ask him about his kids"));
    let s = fscene::answer(&mut w, s.id, 109).unwrap();
    assert!(s.done && !s.outcome.is_empty());
    // Another man, still teaching as you call: calling again once he rings
    // takes his call, and one contact counts.
    if let Some(who) = schools.iter().filter_map(|&h| people::head_coach_of(&w, h)).find(|&x| x != who) {
        let hour = people::makeup(&w, who).hour;
        at(&mut w, 7 * 60);
        phone::call(&mut w, who).unwrap();
        at(&mut w, hour);
        let (said, id) = scenes::ring(&mut w, who).unwrap();
        assert!(said.contains("called back and you took it"), "{said}");
        assert!(phone::waiting(&w).is_empty());
        let s = fscene::open(&mut w, id.expect("his call plays as a talk")).unwrap();
        assert!(s.lines[0].text.contains("calling you back"), "{}", s.lines[0].text);
    }
}

/// A head coach who picks up your call is worth what his call back is: the
/// same talk, with one contact counted, once a week. A counselor's call is
/// the contact alone.
#[test]
fn a_coach_who_picks_up_talks_as_when_he_calls_back() {
    use crate::world::folk::scene as fscene;
    use crate::world::ground::Holder;
    use crate::world::ground::scenes;
    let (mut w, _, _) = college();
    let mon = spring_monday(&w);
    run(&mut w, mon, 1);
    let you = w.career.as_ref().unwrap().coach as u32;
    let h = w.people.iter().find(|p| p.stage == Stage::HighSchool && p.stars >= 3).map(|p| p.hs).unwrap();
    let who = people::head_coach_of(&w, h).unwrap();
    let hour = people::makeup(&w, who).hour;
    at(&mut w, hour);
    let contacts = |w: &World| w.ground.get(who, Holder::Coach(you)).map_or(0, |m| m.contacts);
    let before = contacts(&w);
    let (said, id) = scenes::ring(&mut w, who).unwrap();
    assert!(said.starts_with("You called "), "{said}");
    let s = fscene::open(&mut w, id.expect("he picked up: a talk")).unwrap();
    assert_eq!(scenes::kind_of(&s), Some(scenes::Kind::CoachCall));
    assert!(s.lines[0].text.starts_with("You call "), "{}", s.lines[0].text);
    assert!(!s.done && s.picks.iter().any(|p| p.label == "Ask him about his kids"));
    assert_eq!(contacts(&w), before + 1, "one call, one contact");
    let s = fscene::answer(&mut w, s.id, 109).unwrap();
    assert!(s.done && !s.outcome.is_empty());
    // Again the same week: a quick word, no second talk.
    let (said, id) = scenes::ring(&mut w, who).unwrap();
    assert!(id.is_none() && said.contains("talked already this week"), "{said}");
    // The next week he talks again.
    run(&mut w, mon.add(1), 7);
    at(&mut w, hour);
    assert!(scenes::ring(&mut w, who).unwrap().1.is_some(), "a new week, a new talk");
    let counselor = Who::Counselor(h as u32);
    let hour = people::makeup(&w, counselor).hour;
    at(&mut w, hour);
    let (said, id) = scenes::ring(&mut w, counselor).unwrap();
    assert!(id.is_none() && said.starts_with("You called "), "{said}");
}

/// The morning names who reached a level and who slipped, each with why; a
/// man your program already knew isn't news the first time you deal with him.
#[test]
fn the_morning_names_who_warmed_and_who_cooled() {
    use crate::world::ground::Holder;
    use crate::world::ground::standing::{Contact, Level};
    let (mut w, prog, _) = college();
    let mon = spring_monday(&w);
    run(&mut w, mon, 1);
    assert!(w.ground.week.moved.is_empty(), "nothing to compare with on the first morning");
    w.ground.week.roads.clear();
    // A school that has sent your program kids for years: its counselor
    // knows you before anyone of yours has called.
    let mut free = (0..w.high_schools.len())
        .filter(|&h| w.high_schools[h].coach.is_some() && w.ground.about(Who::Counselor(h as u32)).is_empty());
    let (known, new) = (free.next().unwrap(), free.next().unwrap());
    let (old, fresh) = (Who::Counselor(known as u32), Who::Counselor(new as u32));
    w.programs[prog].hs_pipeline.insert(known, (0.8, w.dates.season));
    w.programs[prog].hs_pipeline.remove(&new);
    assert_eq!(standing::level(&w, prog, old), Level::Known);
    assert_eq!(standing::level(&w, prog, fresh), Level::Stranger);
    let you = w.career.as_ref().unwrap().coach;
    standing::contact(&mut w, prog, Some(you), old, Contact::Call, 1.0, mon);
    standing::contact(&mut w, prog, Some(you), fresh, Contact::Visit, 1.0, mon);
    for m in w.ground.memories.iter_mut().filter(|m| m.who == fresh) {
        m.points = 30.0;
    }
    w.today = mon.add(1);
    week::day(&mut w, mon.add(1));
    let of = |w: &World, who: Who| w.ground.week.moved.iter().find(|m| m.who == who).cloned();
    assert!(of(&w, old).is_none(), "he knew you already: {:?}", of(&w, old));
    let up = of(&w, fresh).expect("he warmed");
    assert_eq!((up.from, up.to), (Level::Stranger as u8, Level::Known as u8));
    assert!(up.why.contains("visit"), "why in words: {}", up.why);
    // The next morning nothing moved; then he cools.
    w.today = mon.add(2);
    week::day(&mut w, mon.add(2));
    assert!(of(&w, fresh).is_none());
    for m in w
        .ground
        .memories
        .iter_mut()
        .filter(|m| m.who == fresh && matches!(m.holder, Holder::Program(_) | Holder::Coach(_)))
    {
        m.points = 10.0;
    }
    w.today = mon.add(3);
    week::day(&mut w, mon.add(3));
    let down = of(&w, fresh).expect("he cooled");
    assert_eq!((down.from, down.to), (Level::Known as u8, Level::Stranger as u8));
}

/// The road is told as it happens: a man's schools show once his day is
/// done, not from the morning they were drawn.
#[test]
fn the_road_shows_once_the_day_has_come() {
    let (mut w, _, _) = college();
    let mon = spring_monday(&w);
    run(&mut w, mon, 2);
    let tue = mon.add(1);
    assert!(w.ground.week.log.iter().any(|x| x.kind == DoneKind::Visit && x.date == tue), "a man was out");
    at(&mut w, 5 * 60);
    assert!(phone::road_day(&w, tue).is_empty(), "at 5 AM nobody has been anywhere");
    at(&mut w, 19 * 60);
    let road = phone::road_day(&w, tue);
    assert!(!road.is_empty() && road.iter().all(|r| r.schools > 0));
    // A man who has called in is no longer a call to come.
    let coming = |w: &World| phone::in_flight(w).iter().filter(|f| f.lands.contains("night call")).count();
    at(&mut w, 18 * 60);
    assert!(coming(&w) > 0);
    at(&mut w, 22 * 60);
    assert_eq!(coming(&w), 0, "every man has called in by 10 PM");
    // The next morning it is yesterday's road, whole.
    run(&mut w, mon.add(2), 1);
    assert_eq!(phone::road_day(&w, tue), road);
}

#[test]
fn a_night_call_that_matters_stops_your_evening() {
    let (mut w, prog, _) = college();
    let mon = spring_monday(&w);
    run(&mut w, mon, 1);
    // A 4-star nobody of yours has seen in person, at a school a man visits.
    let r = w.ground.week.roads.iter().find(|r| r.days & 2 != 0).cloned().expect("a man out Tuesday");
    let i = (0..w.people.len())
        .find(|&i| w.people[i].stage == Stage::HighSchool && w.high_schools[w.people[i].hs].ground_area == r.area)
        .unwrap();
    w.people[i].stars = 5;
    let h = w.people[i].hs as u32;
    w.ground.week.roads.iter_mut().find(|x| x.man == r.man).unwrap().focus = vec![h];
    run(&mut w, mon.add(1), 1);
    let night = w
        .ground
        .week
        .log
        .iter()
        .find(|x| x.kind == DoneKind::NightCall && x.man == Some(r.man) && x.date == mon.add(1))
        .cloned()
        .expect("his night call");
    assert!(night.matters, "{}", night.text);
    let nights = |w: &World| w.live_moments(mon.add(1)).iter().filter(|m| m.what.starts_with("Night call")).count();
    let before = nights(&w);
    assert!(before >= 1);
    phone::hear(&mut w, night.id).unwrap();
    assert_eq!(nights(&w), before - 1, "heard, it stops nothing");
    let _ = prog;
}

#[test]
fn what_you_host_goes_on_the_ledger_and_tires_you() {
    let (mut w, prog, _) = college();
    let sat = crate::calendar::junior_days(w.calendar_division(), w.dates.season).pop().expect("a junior day");
    let ids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(5).collect();
    for &i in &ids {
        w.people[i].cal.visits.push((prog, sat, crate::world::Visit::Unofficial));
    }
    run(&mut w, sat, 1);
    let h = w.ground.week.hours_on(sat);
    assert!((h - 8.0).abs() < 1e-4, "a junior day is your Saturday: {h}");
    assert!(crate::world::scouting::film::time::today(&w) >= 8.0, "the day's hours tire your eye");
    assert_eq!(week::chosen_hours(&w), 0.0, "what you host doesn't take your film hours");
}

#[test]
fn the_may_list_comes_the_day_after_memorial_day() {
    let (mut w, prog, _) = college();
    let mon = spring_monday(&w);
    run(&mut w, mon, 12);
    let may = beat::may_list_day(w.dates.season);
    run(&mut w, may.add(-1), 2);
    let m = w.ground.week.may.clone();
    assert_eq!(m.date, Some(may));
    assert!(!m.lists.is_empty(), "each man's list from the road");
    assert!(m.spots > 0, "open official visit spots");
    assert!(
        m.ranked.iter().all(|id| {
            let i = crate::world::scouting::place(&w, *id).unwrap();
            w.people[i].class_of == w.dates.season + 1
        }),
        "rising seniors only"
    );
    assert!(w.career.as_ref().unwrap().desk.mails.iter().any(|x| x.subject == "The May list"));
    let _ = prog;
}

#[test]
fn a_week_off_in_july_rests_you_and_your_coordinator_holds_the_phones() {
    let (mut w, prog, _) = college();
    let jul = Date::ymd(w.dates.season, 7, 6).on_or_after(Weekday::Mon);
    let apr = Date::ymd(w.dates.season, 4, 20);
    w.today = apr;
    assert!(week::take_off(&mut w, apr, 1).is_err(), "not in the spring");
    w.today = jul.add(-3);
    w.scouting.film.wear = 0.7;
    week::take_off(&mut w, jul, 1).unwrap();
    let h = w.people.iter().find(|p| p.stage == Stage::HighSchool && p.stars >= 3).map(|p| p.hs).unwrap();
    let who: Who = people::head_coach_of(&w, h).unwrap();
    w.ground.week.phone.push(week::CallBack {
        id: 999,
        who,
        date: jul.add(1),
        minute: 13 * 60,
        matters: true,
        state: 0,
        tries: 0,
    });
    run(&mut w, jul, 2);
    assert_eq!(w.scouting.film.wear, 0.0, "your tiredness goes back to zero");
    assert!(
        crate::world::scouting::film::time::can_watch(&w, crate::world::scouting::film::session::Mode::Quick).is_err()
    );
    assert!(phone::call(&mut w, who).is_err(), "your coordinator has the phones");
    assert_eq!(w.ground.week.phone.iter().find(|c| c.id == 999).unwrap().state, 2, "he took the call, as his");
    let _ = prog;
}

#[test]
fn no_seat_no_week() {
    let mut w = World::empty(crate::world::WorldOptions {
        scale: 0.001,
        history_years: 0,
        start_year: 2037,
        ..Default::default()
    });
    let d = w.today;
    week::day(&mut w, d);
    assert!(w.ground.week.monday.is_none() && w.ground.week.log.is_empty(), "the world's own programs have no week");
}

#[test]
fn every_week_names_the_goals_it_serves_off_the_scoreboard() {
    use crate::world::scoreboard::{self, Serves};
    let (w, _, _) = college();
    let first = Date::ymd(2026, 1, 1).on_or_before(Weekday::Mon);
    for k in 0..35 {
        let b = beat::beat(&w, first.add(7 * k));
        let lines = scoreboard::serves_lines(&w, b.serves);
        assert!(!lines.is_empty() && lines.iter().all(|l| !l.contains(['{', '}'])), "week {}: {lines:?}", b.week);
        assert!(lines[0].starts_with("Serves: "), "week {}: {lines:?}", b.week);
    }
    // A week no goal rides on says so, and a week of the class names the class.
    assert_eq!(
        scoreboard::serves_lines(&w, Serves::Nothing),
        vec!["Serves: no goal on your board rides on this week."]
    );
    let signing = beat::beat(&w, first.add(7 * 5));
    assert_eq!(signing.serves, Serves::Class);
    let media = (0..35).map(|k| beat::beat(&w, first.add(7 * k))).find(|b| b.stake == "Your name").expect("media days");
    assert_eq!(media.serves, Serves::Nothing);
    // Each line names a goal on the board, with its light.
    let board = scoreboard::board(&w).expect("a board");
    for s in [Serves::Class, Serves::Season, Serves::Family] {
        for line in
            scoreboard::serves_lines(&w, s).iter().filter(|l| l.starts_with("Serves: ") && !l.contains("no goal"))
        {
            assert!(
                board.rows.iter().any(|r| line.contains(&r.goal) && line.contains(r.light.words())),
                "{s:?}: {line} is not a row of the board"
            );
        }
    }
}

/// Developer's loop DL7: the week's road weighs a board recruit by your
/// staff's own read of what he'll be against your level's starter bar,
/// with his stars as the sign of who else wants him; until your staff has
/// a report on him, by his stars alone.
#[test]
fn the_road_weighs_a_kid_by_your_staffs_read_of_what_he_will_be() {
    use crate::attributes::Attributes;
    let (mut w, prog, _) = college();
    let mon = spring_monday(&w);
    w.today = mon;
    let season = w.dates.season;
    let kids: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].class_of > season)
        .take(3)
        .collect();
    let (gem, star, unread) = (kids[0], kids[1], kids[2]);
    // A raw two-star who will grow far past your bar, a four-star who has
    // grown all he will and sits well under it, a four-star nobody of yours
    // has a report on.
    for (i, stars, now, ceiling) in [(gem, 2, 40.0, 95.0), (star, 4, 25.0, 25.0), (unread, 4, 60.0, 60.0)] {
        let p = &mut w.people[i];
        p.stars = stars;
        p.player.attributes = Attributes::filled(now);
        p.player.ceilings = Attributes::filled(ceiling);
    }
    // A coach of yours saw the first two at practice five weeks ago: his
    // reports are written.
    let man = road::men(&w, prog)[0];
    for i in [gem, star] {
        let id = w.people[i].player.id;
        dept::add(&mut w, id, COACH + man as u32, Kind::Practice, mon.add(-35));
    }
    let g = road::kid_weight(&w, prog, gem);
    let s = road::kid_weight(&w, prog, star);
    let u = road::kid_weight(&w, prog, unread);
    assert_eq!(u, 4.0, "no report: a four-star weighs what his stars do");
    // At the read's top step a kid weighs eight times your usual stars'
    // weight, times the square root of his stars against them; at the
    // bottom a quarter.
    assert!(g >= 8.0 - 1e-9, "the raw two-star your staff reads far over the bar: {g}");
    assert!(s <= 1.0 + 1e-9, "the four-star it reads far under it: {s}");
}

/// Developer's loop DL7: a two-star your man calls special stops your
/// evening. His first look at a kid under the stars you usually sign whom
/// your staff now reads over your bar makes his night call one that
/// matters, and he says why.
#[test]
fn a_night_call_stops_your_evening_for_a_low_star_your_man_calls_special() {
    use crate::attributes::Attributes;
    let (mut w, prog, _) = college();
    let mon = spring_monday(&w);
    run(&mut w, mon, 1);
    let r = w.ground.week.roads.iter().find(|r| r.days & 2 != 0).cloned().expect("a man out Tuesday");
    let i = (0..w.people.len())
        .find(|&i| {
            w.people[i].stage == Stage::HighSchool
                && w.high_schools[w.people[i].hs].ground_area == r.area
                && !w.scouting.dept.looks.contains_key(&w.people[i].player.id)
        })
        .expect("a kid nobody of yours has looked at in his area");
    // A one-star on your board (you offered him) who'll grow far past your bar.
    let p = &mut w.people[i];
    p.stars = 1;
    p.cal.offers.push(prog);
    p.player.attributes = Attributes::filled(40.0);
    p.player.ceilings = Attributes::filled(95.0);
    let h = w.people[i].hs as u32;
    w.ground.week.roads.iter_mut().find(|x| x.man == r.man).unwrap().focus = vec![h];
    run(&mut w, mon.add(1), 1);
    let night = w
        .ground
        .week
        .log
        .iter()
        .find(|x| x.kind == DoneKind::NightCall && x.man == Some(r.man) && x.date == mon.add(1))
        .cloned()
        .expect("his night call");
    assert!(night.ids.contains(&w.people[i].player.id), "he saw him: {}", night.text);
    assert!(night.matters, "{}", night.text);
    let last = crate::world::names::surname_of(&w.people[i].name);
    assert!(night.text.contains(&format!("I know he's a one-star, but {last} can start for us.")), "{}", night.text);
}
