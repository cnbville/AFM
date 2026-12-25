//! National recruiting NR2 (`world/ground/power.rs`): the national power
//! schools. Their head coaches know dozens of staffs, so past Known a
//! contact counts his split attention; word from there reaches its kids'
//! home areas; a far one off the map is a spring stop, one man for one day
//! at that one school, seeing its prospects.

use crate::calendar::{Date, Weekday};
use crate::world::World;
use crate::world::ground::ai::{self, Tie};
use crate::world::ground::people::{self, Holder, Who};
use crate::world::ground::staff::{self, pull};
use crate::world::ground::standing::{self, Contact, Level};
use crate::world::ground::week::{self, DoneKind, beat, plan};
use crate::world::ground::{areas, power, word};
use crate::world::hs_year::{HS_STAT_COUNT, HsLine};
use crate::world::scouting::dept;
use crate::world::scouting::readers::COACH;
use crate::world::{Stage, World as W};

/// The tiny college seat (an FBS head coach).
fn seat() -> (World, usize) {
    let w = super::legacy::seat("college");
    let prog = w.seat.and_then(|s| s.program).unwrap();
    (w, prog)
}

/// Coached schools outside your state, a flight away, each in its own area.
fn far_schools(w: &W, prog: usize, n: usize) -> Vec<usize> {
    let home = w.programs[prog].state;
    let mut v: Vec<usize> = Vec::new();
    for h in 0..w.high_schools.len() {
        let s = &w.high_schools[h];
        if s.state == home || s.coach.is_none() || !areas::trip_to_area(w, prog, s.ground_area).flight() {
            continue;
        }
        if v.iter().any(|&x| w.high_schools[x].ground_area == s.ground_area) {
            continue;
        }
        v.push(h);
        if v.len() == n {
            break;
        }
    }
    assert_eq!(v.len(), n, "far coached schools in their own areas");
    v
}

/// Pros made into this school's kids of a class, none signed, on its roster.
fn kids_at(w: &mut W, h: usize, class_of: i32, stars: u8, n: usize) -> Vec<usize> {
    let taken: Vec<usize> = w.high_schools.iter().flat_map(|s| s.roster.iter().copied()).collect();
    let idx: Vec<usize> =
        (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::Pro && !taken.contains(&i)).take(n).collect();
    assert_eq!(idx.len(), n, "pros to make into kids");
    let st = w.high_schools[h].state;
    for &i in &idx {
        let p = &mut w.people[i];
        p.stage = Stage::HighSchool;
        p.pro = None;
        p.class_of = class_of;
        p.player.age = 17;
        p.hs = h;
        p.home_state = st;
        p.stars = stars;
        p.path.clear();
        p.cal.signed = None;
        p.hs_lines.clear();
    }
    w.high_schools[h].roster.extend(idx.iter().copied());
    idx
}

/// A season he played at another school.
fn played_at(w: &mut W, i: usize, school: usize) {
    let pos = w.people[i].player.position;
    let year = (w.year - 1) as i16;
    w.people[i].hs_lines.push(HsLine { year, school: school as u32, pos, games: 10, s: [0; HS_STAT_COUNT], listed: 0 });
}

fn head(w: &W, h: usize) -> Who {
    people::head_coach_of(w, h).expect("a head coach")
}

#[test]
fn past_known_a_national_head_coach_splits_his_attention() {
    // Up to Known a gain counts in full, the rest at his share.
    assert_eq!(power::crowded(10.0, 6.0, 0.25), 6.0);
    assert_eq!(power::crowded(30.0, 8.0, 0.25), 2.0);
    assert_eq!(power::crowded(22.0, 7.0, 0.5), 3.0 + 2.0);
    assert_eq!(power::crowded(30.0, -5.0, 0.25), -5.0, "a loss is never split");

    let (mut w, prog) = seat();
    let h = far_schools(&w, prog, 1)[0];
    let who = head(&w, h);
    assert_eq!(power::split(&w, who), 1.0, "a school that isn't national");
    w.high_schools[h].national = true;
    w.ground.ai.crowd = vec![(h as u32, 12)];
    assert_eq!(power::split(&w, who), 1.0, "a dozen staffs he keeps up with");
    w.ground.ai.crowd = vec![(h as u32, 24)];
    assert_eq!(power::split(&w, who), 0.5);
    w.ground.ai.crowd = vec![(h as u32, 80)];
    assert_eq!(power::split(&w, who), power::CROWD_MIN, "never below a quarter");
    // His coordinators share the school's crowd.
    if let Some(oc) = w.high_schools[h].oc {
        assert_eq!(power::split(&w, Who::Coach(oc as u32)), power::CROWD_MIN);
    }

    // The same visit by the same man, past Known: a quarter at the crowded
    // school.
    let hc = w.programs[prog].head_coach;
    let man = staff::men(&w, prog).into_iter().find(|&c| Some(c) != hc).expect("an assistant");
    let gain = |w: &mut W, d: Date| -> f32 {
        let holder = Holder::Coach(man as u32);
        let m = standing::entry(&mut w.ground, 0.0, who, holder, d);
        m.points = 30.0;
        m.contacts = 10;
        m.met = d.add(-2000);
        m.known_since = Some(d.add(-800));
        m.recent.clear();
        m.week = (0, 0);
        standing::contact(w, prog, Some(man), who, Contact::Visit, 1.0, d);
        w.ground.get(who, holder).unwrap().points - 30.0
    };
    let d = w.today;
    w.high_schools[h].national = false;
    let open = gain(&mut w, d);
    w.high_schools[h].national = true;
    let crowded = gain(&mut w, d.add(10));
    assert!(open > 1.0, "a visit counts: {open}");
    assert!((crowded - open * power::CROWD_MIN).abs() < 1e-4, "a quarter: {open} against {crowded}");
    // The AI's staffs meet the same crowd.
    let other = (0..w.programs.len()).find(|&p| p != prog && w.programs[p].plays(w.year)).unwrap();
    let theirs = staff::men(&w, other).into_iter().next().unwrap_or(0);
    let Who::Coach(c) = who else { unreachable!() };
    let k = ai::tie_key(c, Holder::Coach(theirs as u32));
    w.ground.ai.ties.0.insert(
        k,
        Tie {
            points: 30.0,
            met: d.add(-2000),
            known: Some(d.add(-800)),
            last: d.add(-30),
            contacts: 10,
            ..Tie::default()
        },
    );
    ai::contact(&mut w, other, theirs, c, false, d.add(20));
    let ai_gain = w.ground.ai.ties.0[&k].points - 30.0;
    w.high_schools[h].national = false;
    w.ground.ai.ties.0.get_mut(&k).unwrap().points = 30.0;
    ai::contact(&mut w, other, theirs, c, false, d.add(40));
    let ai_open = w.ground.ai.ties.0[&k].points - 30.0;
    assert!((ai_gain - ai_open * power::CROWD_MIN).abs() < 1e-4, "the AI's: {ai_open} against {ai_gain}");
}

#[test]
fn the_crowd_counts_the_staffs_known_with_him_and_your_why_says_so() {
    let (mut w, prog) = seat();
    let h = far_schools(&w, prog, 1)[0];
    w.high_schools[h].national = true;
    let who = head(&w, h);
    let Who::Coach(c) = who else { unreachable!() };
    power::count(&mut w);
    let before = power::crowd(&w, h);
    // Five staffs Known with him by their work, one still a stranger, and
    // your own seat, which the world's count leaves out.
    let d = w.today;
    let others: Vec<usize> = (0..w.programs.len())
        .filter(|&p| p != prog && w.programs[p].plays(w.year))
        .filter(|&p| standing::holders(&w, p).into_iter().all(|x| standing::base(&w, who, x) < Level::Known.floor()))
        .take(6)
        .collect();
    assert_eq!(others.len(), 6, "programs that don't know him yet");
    for (k, &p) in others.iter().enumerate() {
        let points = if k < 5 { 30.0 } else { 10.0 };
        w.ground
            .ai
            .ties
            .0
            .insert(ai::tie_key(c, Holder::Program(p as u32)), Tie { points, met: d, last: d, ..Tie::default() });
    }
    w.ground
        .ai
        .ties
        .0
        .insert(ai::tie_key(c, Holder::Program(prog as u32)), Tie { points: 40.0, met: d, last: d, ..Tie::default() });
    power::count(&mut w);
    assert_eq!(power::crowd(&w, h), before + 5, "five more staffs Known with him");
    // The count is taken on the first of each month, as the AI's day runs.
    w.ground.ai.crowd.clear();
    let first = Date::ymd(d.parts().0 + 1, 3, 1);
    ai::day(&mut w, first);
    assert_eq!(power::crowd(&w, h), before + 5);
    assert_eq!(w.ground.ai.crowd_month, (d.parts().0 + 1) * 12 + 3);

    // Your why says how many he knows, and since when you're one of them.
    let n = before as usize + 5;
    let why = standing::why(&w, prog, who);
    if standing::level(&w, prog, who) < Level::Known {
        assert!(why.contains(&format!("he knows {n} programs")), "{why}");
    }
    let holder = Holder::Program(prog as u32);
    let m = standing::entry(&mut w.ground, 0.0, who, holder, d);
    m.points = 90.0;
    m.known_since = Some(Date::ymd(2025, 4, 14));
    let why = standing::why(&w, prog, who);
    assert!(why.contains(&format!("he knows {} programs, yours since April 2025", n + 1)), "{why}");
    let words = power::crowd_words(&w, prog, h);
    assert!(words.ends_with(&format!("knows {} programs, us among them", n + 1)), "{words}");
}

#[test]
fn word_from_a_national_school_reaches_its_kids_home_areas() {
    let (mut w, prog) = seat();
    let s = far_schools(&w, prog, 6);
    let (h, olds) = (s[0], &s[1..]);
    let year = w.year;
    // Kids from away: four from the first old school, three, two and one
    // from the others; one more who never left.
    for (k, n) in [4, 3, 2, 1].into_iter().enumerate() {
        for i in kids_at(&mut w, h, year + 1, 3, n) {
            played_at(&mut w, i, olds[k]);
            played_at(&mut w, i, h);
        }
    }
    kids_at(&mut w, h, year + 1, 3, 1);
    let area = |x: usize| w.high_schools[x].ground_area;
    let homes: Vec<u16> = (0..3).map(|k| area(olds[k])).collect();
    assert_eq!(power::home_areas(&w, h), homes, "the three areas with the most kids from away");

    let from = head(&w, h);
    let reached =
        |w: &W| -> Vec<(Who, Date)> { w.ground.travel.iter().filter(|t| !t.close).map(|t| (t.to, t.due)).collect() };
    let d = w.today;
    word::spread_words(&mut w, prog, from, 10.0, true, true, true, "he heard what you did for Reyes".into(), d);
    let before = reached(&w);
    assert!(
        !olds.iter().any(|&o| before.iter().any(|x| x.0 == head(&w, o))),
        "a school that isn't national: only its own area"
    );
    w.ground.travel.clear();
    w.high_schools[h].national = true;
    word::spread_words(&mut w, prog, from, 10.0, true, true, true, "he heard what you did for Reyes".into(), d);
    let got = reached(&w);
    for k in 0..3 {
        let them = head(&w, olds[k]);
        let due = got.iter().find(|x| x.0 == them).unwrap_or_else(|| panic!("home area {k} hears it: {got:?}")).1;
        assert!(d.days_to(due) >= 5 + word::HOME_LAG, "a few days later than his own area");
    }
    assert!(!got.iter().any(|x| x.0 == head(&w, olds[3])), "the fourth home area waits: {got:?}");
    // A boarder who came at 14 from another state, with no line elsewhere:
    // his home is his home state's richest area.
    let far_state = w.high_schools[olds[3]].state;
    assert_ne!(far_state, w.high_schools[h].state);
    for i in kids_at(&mut w, h, year + 1, 3, 5) {
        w.people[i].home_state = far_state;
    }
    let first = power::home_areas(&w, h)[0];
    assert_eq!(areas::area(first).state, far_state, "five boarders from there lead");
    // A small moment reaches only the people there who know you already.
    w.ground.travel.clear();
    word::spread_words(&mut w, prog, from, 2.0, true, false, true, "he heard good things".into(), d);
    let small = reached(&w);
    for (who, _) in &small {
        assert!(w.ground.get(*who, Holder::Program(prog as u32)).is_some(), "{who:?} knows you");
    }
}

#[test]
fn the_stops_are_far_national_schools_off_the_map_worth_their_place() {
    let (mut w, prog) = seat();
    let s = far_schools(&w, prog, 3);
    for &h in &s {
        w.high_schools[h].national = true;
    }
    let a = |x: usize| w.high_schools[x].ground_area;
    let read = pull::Read { powers: vec![(s[0], 5.0, 9), (s[1], 1.0, 2), (s[2], 6.0, 4)], ..Default::default() };
    // The last area the map kept is worth 2: the first passes, the second
    // only with its board need, the third's area is on the map already.
    let kept = vec![a(s[2])];
    let got = power::stops(&w, prog, &read, &kept, 2.0, |_| 0.0);
    assert_eq!(got, vec![s[0] as u32]);
    let got = power::stops(&w, prog, &read, &kept, 2.0, |h| if h == s[1] { 0.5 } else { 0.0 });
    assert_eq!(got, vec![s[0] as u32, s[1] as u32]);
    // A school in reach by car is the map's, never a stop.
    let home = (0..w.high_schools.len()).find(|&h| !areas::trip_to_area(&w, prog, a(h)).flight()).unwrap();
    w.high_schools[home].national = true;
    let read = pull::Read { powers: vec![(home, 9.0, 9)], ..Default::default() };
    assert!(power::stops(&w, prog, &read, &[], 1.0, |_| 0.0).is_empty());
    // The read itself carries every national school as its own node.
    let r = pull::read(&w, prog);
    let n = w.high_schools.iter().filter(|x| x.national).count();
    assert_eq!(r.powers.len(), n);
}

#[test]
fn a_spring_stop_is_one_man_one_day_at_that_one_school() {
    let (mut w, prog) = seat();
    staff::ready(&mut w);
    let h = far_schools(&w, prog, 1)[0];
    let area = w.high_schools[h].ground_area;
    w.high_schools[h].national = true;
    w.ground.staff.beats.retain(|b| b.area != area);
    let next = crate::world::front_office::college::next_class(&w);
    kids_at(&mut w, h, next, 4, 14);
    kids_at(&mut w, h, next, 1, 3);
    w.ground.staff.proposal.powers = vec![h as u32];
    w.ground.ai.crowd = vec![(h as u32, 31)];

    let (start, _) = beat::spring_road(&w, prog, w.dates.season).expect("a spring road");
    let mon = start.on_or_after(Weekday::Mon);
    w.today = mon;
    w.played = 0;
    week::day(&mut w, mon);
    let r =
        w.ground.week.roads.iter().find(|r| r.power).cloned().unwrap_or_else(|| panic!("{:?}", w.ground.week.roads));
    assert_eq!(r.area, area);
    assert!(r.flight, "a flight");
    assert_eq!(r.days.count_ones(), 1, "one day: {r:?}");
    assert_eq!(r.focus, vec![h as u32]);
    assert_eq!(r.kids.len(), power::STOP_KIDS, "its four-stars, a dozen at most");
    assert!(r.why.starts_with(&format!("A day at {}: Coach ", w.school_name(h))), "{}", r.why);
    assert!(r.why.contains("knows 31 programs, not us yet") || r.why.contains("us among them"), "{}", r.why);
    let man = r.man;
    let letter = plan::letter_for(&w, mon).expect("the Monday letter").clone();
    let line = format!("{}: {}, a day in ", week::last_name(&w, man), w.school_name(h));
    assert!(letter.iter().any(|l| l.starts_with(&line)), "{line} in {letter:?}");

    // The day plays at that one school: its prospects seen.
    let day = mon.add(r.days.trailing_zeros() as i32);
    for k in 1..=mon.days_to(day) {
        let d = mon.add(k);
        w.today = d;
        w.played = 0;
        week::day(&mut w, d);
        dept::day(&mut w, d);
    }
    let visits: Vec<_> = w
        .ground
        .week
        .log
        .iter()
        .filter(|x| x.kind == DoneKind::Visit && x.man == Some(man) && x.date == day)
        .map(|x| x.school)
        .collect();
    assert_eq!(visits, vec![Some(h as u32)], "the whole day at the school");
    let seen = w.scouting.dept.days_log.iter().filter(|x| x.0 == day && x.1 == COACH + man).count();
    assert!(seen >= power::STOP_KIDS, "its prospects seen: {seen}");
    assert_eq!(staff::worked_last(&w, area), Some(day));

    // Next week it waits six weeks.
    let mon2 = mon.add(7);
    w.today = mon2;
    w.played = 0;
    week::day(&mut w, mon2);
    assert!(!w.ground.week.roads.iter().any(|r| r.power), "{:?}", w.ground.week.roads);
}
