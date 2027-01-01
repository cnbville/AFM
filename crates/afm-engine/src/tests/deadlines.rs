//! Exploding offers (`world/deadlines`, `docs/design/exploding-offers.md`):
//! an offer with a day on it, yours and other schools'.

use crate::calendar::Date;
use crate::calendar::anchors::{early_signing, signing_day};
use crate::calendar::text::date_words;
use crate::same::Same;
use crate::world::background::Decider;
use crate::world::data::Division;
use crate::world::deadlines::{self, Deadline, Ends, Extra, State, staffs, yours};
use crate::world::front_office::college::{self as desk, NoPlace};
use crate::world::{CommitTiming, Stage, Visit, World, counts, recruiting as rec};

/// A college seat with a roster small enough that the class has room.
fn seat() -> (World, usize) {
    let mut w = super::legacy::seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(17);
    w.programs[mine].roster.truncate(20);
    w.front_office.fill_board = false;
    desk::ready(&mut w);
    w.front_office.college.board.clear();
    (w, mine)
}

/// The open recruits of the class signing next.
fn open(w: &World) -> Vec<usize> {
    let class = rec::next_class(w);
    (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool && p.class_of == class && p.cal.commit.is_none() && p.cal.signed.is_none()
        })
        .collect()
}

/// The AI schools of your level with head coaches, the biggest names first
/// (no service academy: few kids can choose one).
fn schools(w: &World, mine: usize) -> Vec<usize> {
    let mut v: Vec<usize> = (0..w.programs.len())
        .filter(|&j| {
            let p = &w.programs[j];
            j != mine
                && p.division == w.programs[mine].division
                && p.head_coach.is_some()
                && !crate::world::ncaa::service_academy(p)
        })
        .collect();
    v.sort_by(|&a, &b| w.programs[b].prestige.same_cmp(&w.programs[a].prestige).then(a.cmp(&b)));
    v
}

/// The two biggest of them.
fn rivals(w: &World, mine: usize) -> (usize, usize) {
    let v = schools(w, mine);
    (v[0], v[1])
}

fn date(w: &World, i: usize, prog: usize, by: Date, ends: Ends) -> Deadline {
    Deadline {
        id: w.people[i].player.id,
        prog,
        coach: deadlines::coach_of(w, prog).unwrap(),
        set: w.today,
        by,
        ends,
        state: State::Open,
        answers: by,
        more: 0,
        asked: Some(w.today),
        stands: false,
        left: 1,
        soft: 0.0,
        known: false,
        next: None,
    }
}

/// The days from today to `to`, one evening at a time.
fn evenings(w: &mut World, to: Date) {
    while w.today <= to {
        let d = w.today;
        deadlines::evening(w, d);
        w.today = d.add(1);
    }
}

#[test]
fn a_date_lowers_what_he_needs_and_never_wins_a_school_he_puts_second() {
    use deadlines::need;
    let bar = 0.08;
    assert!((need(bar, 0.0, 0.0, None, false) - bar).abs() < 1e-9, "a date nobody believes changes nothing");
    let (some, sure) = (need(bar, 0.0, 0.4, None, false), need(bar, 0.0, 0.9, None, false));
    assert!(sure < some && some < bar, "the more he believes it, the less he waits for: {some} {sure}");
    assert!(need(bar, 0.03, 0.6, None, false) > need(bar, 0.0, 0.6, None, false), "a push costs");
    assert!(need(bar, 0.2, 0.05, None, false) > bar, "and can cost more than the date gains");
    assert!(need(bar, 0.0, 0.8, None, true) < need(bar, 0.0, 0.8, None, false), "his only offer is dear");
    assert!(need(bar, 0.0, 0.8, Some(0.05), false) < bar, "what goes with the day counts");
    for q in [0.1, 0.5, 0.95] {
        assert!(need(bar, 0.0, q, Some(9.0), true) >= 0.0, "never a school that isn't first with him");
    }
}

#[test]
fn he_uses_the_time_he_is_given() {
    let set = Date::ymd(2037, 6, 7);
    let by = set.add(9);
    let days: Vec<i32> = (0..4000).map(|id| deadlines::answer_day(11, id, set, by).days_to(by)).collect();
    let share = |n: i32| days.iter().filter(|&&x| x == n).count() as f64 / days.len() as f64;
    assert!((0.40..0.50).contains(&share(0)), "the last day: {}", share(0));
    assert!((0.25..0.35).contains(&share(1)), "the day before: {}", share(1));
    assert!(days.iter().all(|&x| (0..=5).contains(&x)), "nobody answers in the first half");
    assert_eq!(deadlines::answer_day(11, 3, set, set.add(1)), set.add(1), "a day's notice is used up");
}

#[test]
fn pride_and_a_family_that_wants_time_push_back() {
    let (mut w, _) = seat();
    let i = open(&w)[0];
    let p = &mut w.people[i];
    p.family.decider = Decider::Himself;
    let t = &mut p.player.personality.traits;
    (t.ego, t.loyalty, t.adaptability) = (5, 8, 14);
    p.player.personality.competitiveness = 17.0;
    assert_eq!(deadlines::push_of(p, 9).sum(), 0.0, "a week's notice to an easy kid is no push");
    let short = deadlines::push_of(p, 2).sum();
    p.player.personality.traits.ego = 18;
    p.family.decider = Decider::Handler;
    let hard = deadlines::push_of(p, 2).sum();
    assert!(short > 0.0 && hard > 2.0 * short, "{short} {hard}");
}

#[test]
fn going_early_costs_him_the_schools_he_has_not_seen() {
    let (mut w, mine) = seat();
    let (a, b) = rivals(&w, mine);
    let i = open(&w)[0];
    let day = w.today;
    let on = |w: &mut World, prog: usize, visits: Vec<(usize, Date, Visit)>| {
        let p = &mut w.people[i];
        p.cal.offers = vec![a, b];
        p.cal.early_offers.clear();
        p.cal.commit_timing = Some(CommitTiming::Late);
        p.cal.visits = visits;
        let x = date(w, i, prog, day.add(8), Ends::Place);
        deadlines::weigh(w, i, &x).unwrap()
    };
    let full = vec![(a, day, Visit::Official), (b, day, Visit::Official)];
    let first = on(&mut w, a, full.clone());
    let next = first.next.unwrap();
    assert_eq!(next, b);
    assert_eq!(first.push.unseen, 0.0, "he has seen it");
    // A school far away he has never been to, then one he knows from a game.
    let far = w
        .programs
        .iter()
        .position(|q| {
            q.division == w.programs[b].division
                && !crate::world::recruiting::knows_campus(&w.high_schools, &w.people[i], q)
        })
        .unwrap();
    let blind = {
        let p = &mut w.people[i];
        p.cal.offers = vec![a, far];
        p.cal.visits = vec![(a, day, Visit::Official)];
        let x = date(&w, i, a, day.add(8), Ends::Place);
        deadlines::weigh(&w, i, &x).unwrap().push.unseen
    };
    let known = {
        let p = &mut w.people[i];
        p.cal.visits.push((far, day, Visit::Unofficial));
        let x = date(&w, i, a, day.add(8), Ends::Place);
        deadlines::weigh(&w, i, &x).unwrap().push.unseen
    };
    assert!(blind > known && known > 0.0, "{blind} {known}");
    assert_eq!(first.push.early, 0.0, "he has had his official visit there");
}

#[test]
fn he_answers_another_schools_date_by_the_rule_he_answers_yours() {
    let (mut w, mine) = seat();
    let (a, b) = rivals(&w, mine);
    let i = open(&w)[0];
    let p = &mut w.people[i];
    p.cal.offers = vec![a, b];
    p.cal.early_offers.clear();
    p.cal.commit_timing = Some(CommitTiming::Late);
    p.cal.visits.clear();
    let x = date(&w, i, a, w.today.add(8), Ends::Place);
    let r = deadlines::weigh(&w, i, &x).unwrap();
    let own = desk::hs_bar(&w, i);
    assert!(r.push.early > 0.0, "weeks before his own day, and he hasn't been there");
    assert!(r.bar > 1.5 * own, "with no date on it he'd wait for his day: {} {own}", r.bar);
    let asked = deadlines::need(own, r.push.sum(), r.belief, None, r.alone);
    assert!((r.need - asked).abs() < 1e-12 && r.need < r.bar, "{} {asked}", r.need);
}

#[test]
fn your_date_before_his_official_visit_with_you_comes_early() {
    let (mut w, mine) = seat();
    let read = |w: &World, i: usize| yours::weigh(w, i, yours::open(w, w.people[i].player.id).unwrap()).unwrap();
    // A man your date asks something of: one who needs nothing more from you
    // needs no less for a visit.
    let i = open(&w)
        .into_iter()
        .find(|&i| {
            w.people[i].cal.commit_timing = Some(CommitTiming::Late);
            let x = date(&w, i, mine, w.today.add(8), Ends::Place);
            w.deadlines.put(x);
            read(&w, i).need > 0.0
        })
        .expect("a man who weighs it");
    let before = read(&w, i);
    assert!(before.push.early > 0.0, "weeks before his own day, and he hasn't been here");
    let day = w.today;
    w.people[i].cal.visits.push((mine, day, Visit::Official));
    let after = read(&w, i);
    assert!(after.push.early == 0.0 && after.need < before.need, "{} {}", after.need, before.need);
}

#[test]
fn what_he_believes_reads_the_places_the_record_and_who_he_is() {
    let (mut w, mine) = seat();
    let (j, _) = rivals(&w, mine);
    let i = open(&w)[0];
    let coach = deadlines::coach_of(&w, j).unwrap();
    w.people[i].stars = 3;
    let q = |w: &World, left: u8, more: u8| deadlines::belief(w, i, j, coach, left, more, false);
    assert!(q(&w, 1, 0) > q(&w, 2, 0) && q(&w, 2, 0) > q(&w, 5, 0), "the fewer places, the truer");
    assert!(q(&w, 1, 1) < q(&w, 1, 0), "a day moved once can move again");
    let plain = q(&w, 1, 0);
    w.people[i].stars = 5;
    assert!(q(&w, 1, 0) < plain, "nobody believes a school walks away from a five-star");
    w.people[i].stars = 3;
    w.deadlines.names.push((coach, 0.0, 6.0));
    let bluffed = q(&w, 1, 0);
    w.deadlines.names[0] = (coach, 6.0, 0.0);
    assert!(bluffed < 0.75 * plain && q(&w, 1, 0) > plain, "a coach who let dates slide is known for it");
}

/// Two schools after him: the first of his race and the next, with the date
/// on `on`, what it weighs with him.
fn raced(
    w: &mut World,
    mine: usize,
    first: bool,
    ok: impl Fn(&deadlines::Weighed) -> bool,
) -> (usize, usize, Deadline) {
    raced_beside(w, mine, first, &[], ok)
}

/// [`raced`] with the offers of these schools too, none of them the one
/// with the date.
fn raced_beside(
    w: &mut World,
    mine: usize,
    first: bool,
    beside: &[usize],
    ok: impl Fn(&deadlines::Weighed) -> bool,
) -> (usize, usize, Deadline) {
    let v = schools(w, mine);
    let by = w.today.add(8);
    let men = open(w);
    // Every man with every pair of neighbours among the biggest names: one
    // pair a man left too few to find a rare man among, so a change
    // elsewhere in the world could leave none.
    let tries = (0..20).flat_map(|k| men.iter().enumerate().map(move |(n, &i)| ((n + k) % 20, i)));
    for (n, i) in tries {
        let (a, b) = (v[n], v[n + 1]);
        let p = &mut w.people[i];
        p.cal.offers = [&[a, b], beside].concat();
        p.cal.early_offers.clear();
        p.cal.commit_timing = Some(CommitTiming::Late);
        // He has seen them all: he waits for nothing but his own mind.
        p.cal.visits = p.cal.offers.iter().map(|&j| (j, w.today, Visit::Official)).collect();
        let race = desk::race_at(w, i);
        let on = race[usize::from(!first)].0;
        if beside.contains(&on) {
            continue;
        }
        let x = date(w, i, on, by, Ends::Place);
        if deadlines::weigh(w, i, &x).is_some_and(|r| ok(&r)) {
            return (i, on, x);
        }
    }
    panic!("no such recruit");
}

#[test]
fn he_says_yes_by_the_day_when_waiting_costs_more() {
    let (mut w, mine) = seat();
    // Not enough on his own, enough with the place at stake.
    let (i, j, x) = raced(&mut w, mine, true, |r| r.yes() && !r.own_yes());
    w.deadlines.put(x);
    evenings(&mut w, x.by.add(-1));
    assert!(w.people[i].cal.commit.is_none(), "he takes his time");
    evenings(&mut w, x.by);
    assert_eq!(w.people[i].cal.commit.map(|c| (c.0, c.1)), Some((j, x.by)));
    let y = deadlines::last_on(&w, x.id, j).unwrap();
    assert_eq!(y.state, State::Yes(x.by));
    assert!(y.soft > 0.0, "a pressed yes");
    let k = w.programs[j].division as usize;
    assert_eq!(w.log.offer_dates[k][1], 1);
    // It holds him less, and less so as the weeks go by.
    let now = deadlines::held_share(&w, x.id, j);
    w.today = x.by.add(30);
    let later = deadlines::held_share(&w, x.id, j);
    w.today = x.by.add(70);
    assert!(now < later && later < 1.0 && deadlines::held_share(&w, x.id, j) == 1.0, "{now} {later}");
    assert!(w.people[i].notes.iter().any(|n| n.contains("had given him until")), "{:?}", w.people[i].notes.last());
}

#[test]
fn a_school_he_puts_second_loses_him_and_gives_the_place_away() {
    let (mut w, mine) = seat();
    let (i, j, mut x) = raced(&mut w, mine, false, |r| r.lead < -0.05);
    // A hard staff with the next man waiting does what it said.
    let next = open(&w).into_iter().find(|&k| k != i).unwrap();
    x.next = Some(w.people[next].player.id);
    let head = w.programs[j].head_coach.unwrap();
    w.coaches[head].personality.temper = 20.0;
    w.people[i].stars = 1;
    w.deadlines.put(x);
    evenings(&mut w, x.by);
    assert!(w.people[i].cal.commit.is_none());
    match deadlines::last_on(&w, x.id, j).unwrap().state {
        State::Gone(d) => {
            assert_eq!(d, x.by);
            assert!(!w.people[i].cal.offers.contains(&j), "the offer is off his list");
            assert!(deadlines::barred(&w, x.id, j, d.add(10)) && !deadlines::barred(&w, x.id, j, d.add(60)));
            assert_eq!(deadlines::shut(&w, x.id, d.add(10)), vec![j]);
            assert_eq!(w.deadlines.name(x.coach), (1.0, 0.0), "he did what he said");
        }
        State::Slid(_) => {
            assert!(w.people[i].cal.offers.contains(&j));
            assert_eq!(w.deadlines.name(x.coach), (0.0, 1.0));
        }
        s => panic!("{s:?}"),
    }
}

/// December's early period is Division I's. A small college's class signs
/// from February on, so its dates can run past it.
#[test]
fn a_small_colleges_date_can_run_past_december() {
    let (mut w, mine) = seat();
    let class = rec::next_class(&w);
    let (early, february) = (early_signing(class - 1).unwrap(), signing_day(class - 1));
    w.today = early.add(-7);
    assert_eq!(rec::next_class(&w), class);
    assert_eq!(yours::last_day(&w), early.add(-1));
    w.programs[mine].division = Division::NAIA;
    let last = yours::last_day(&w);
    assert!(early < last && last < february, "{last:?}");
    for to in [Division::FBS, Division::NAIA] {
        assert_eq!(yours::next_signing(&w, to, early), february, "once Division I has signed");
    }
}

#[test]
fn a_school_that_drops_football_takes_its_dates_with_it() {
    let (mut w, mine) = seat();
    let (a, b) = rivals(&w, mine);
    let i = open(&w)[0];
    let by = w.today.add(8);
    w.people[i].cal.offers = vec![a, b];
    for j in [a, b] {
        let x = date(&w, i, j, by, Ends::Place);
        w.deadlines.put(x);
    }
    let (id, d) = (w.people[i].player.id, w.today);
    rec::release_class(&mut w, a);
    assert_eq!(deadlines::last_on(&w, id, a).unwrap().state, State::Off(d));
    assert_eq!(deadlines::last_on(&w, id, b).unwrap().state, State::Open, "the other school's day runs on");
}

#[test]
fn a_date_goes_with_the_coach_who_gave_it_and_with_his_word_elsewhere() {
    let (mut w, mine) = seat();
    let (a, b) = rivals(&w, mine);
    let v = open(&w);
    let (one, two) = (v[0], v[1]);
    let by = w.today.add(8);
    for i in [one, two] {
        w.people[i].cal.offers = vec![a, b];
        let x = date(&w, i, a, by, Ends::Place);
        w.deadlines.put(x);
    }
    let d = w.today;
    rec::commit_now(&mut w, one, b, d, false);
    assert_eq!(deadlines::last_on(&w, w.people[one].player.id, a).unwrap().state, State::Elsewhere(d));
    w.programs[a].head_coach = w.programs[b].head_coach;
    deadlines::evening(&mut w, d);
    assert_eq!(deadlines::last_on(&w, w.people[two].player.id, a).unwrap().state, State::Off(d));
}

#[test]
fn a_staff_dates_the_last_place_and_keeps_to_its_limits() {
    let (mut w, mine) = seat();
    let (a, b) = rivals(&w, mine);
    // In season for dates: four months before anybody signs.
    w.today = Date::ymd(w.dates.season, 9, 12);
    let v = open(&w);
    let mut rows = Vec::new();
    for (n, &i) in v.iter().take(60).enumerate() {
        w.people[i].cal.commit_timing = Some(CommitTiming::Late);
        w.people[i].cal.offers = vec![a, b];
        let next = Some((v[(n + 1) % v.len()], 0.02));
        rows.push(staffs::Row { prog: a, person: i, left: 1, next, holds: true, raise: false });
        rows.push(staffs::Row { prog: b, person: i, left: 0, next, holds: true, raise: false });
    }
    let start = w.today;
    for week in 0..30 {
        staffs::week(&mut w, rows.clone());
        let on: Vec<&Deadline> = w.deadlines.dates.iter().filter(|x| x.open()).collect();
        assert!(on.len() <= 2, "a couple at once: {}", on.len());
        let spots: Vec<_> = on.iter().map(|x| w.people[w.person_at(x.id).unwrap()].player.position).collect();
        assert!(spots.len() < 2 || spots[0] != spots[1], "one at a spot");
        for x in &on {
            assert_eq!(x.prog, a, "nobody dates a place it hasn't got");
            assert!((3..=27).contains(&x.set.days_to(x.by)), "{:?}", x);
            assert!(x.by < yours::next_signing(&w, w.programs[a].division, w.today));
        }
        w.today = start.add(week);
        for x in &mut w.deadlines.dates {
            if x.open() && week % 3 == 2 {
                x.state = State::Off(start);
            }
        }
    }
    assert!(w.deadlines.dates.len() >= 4, "it uses them: {}", w.deadlines.dates.len());
}

#[test]
fn a_staff_asks_the_man_it_thinks_would_come_and_waits_for_one_far_above_its_class() {
    let (mut w, mine) = seat();
    let (a, b) = rivals(&w, mine);
    let start = Date::ymd(w.dates.season, 9, 12);
    let men: Vec<usize> = open(&w).into_iter().take(80).collect();
    for &i in &men {
        w.people[i].cal.commit_timing = Some(CommitTiming::Late);
        w.people[i].cal.offers = vec![a, b];
    }
    // The dates set in sixty weeks of the same board, on the men with an
    // even place in it and on the others.
    let mut count = |stars: [u8; 2], holds: [bool; 2]| {
        let mut rows = Vec::new();
        for (n, &i) in men.iter().enumerate() {
            w.people[i].stars = stars[n % 2];
            let next = Some((men[(n + 1) % men.len()], 0.02));
            rows.push(staffs::Row { prog: a, person: i, left: 1, next, holds: holds[n % 2], raise: false });
        }
        let even: Vec<u32> = men.iter().step_by(2).map(|&i| w.people[i].player.id).collect();
        let mut n = [0; 2];
        for day in 0..60 {
            w.today = start.add(day);
            staffs::week(&mut w, rows.clone());
            for x in std::mem::take(&mut w.deadlines.dates) {
                n[usize::from(!even.contains(&x.id))] += 1;
            }
        }
        n
    };
    let [likes, others] = count([2, 2], [true, false]);
    assert!(likes >= 20 && likes > 3 * others, "{likes} {others}");
    let [usual, above] = count([2, 5], [true, true]);
    assert!(above > 0 && 2 * usual > 3 * above, "{usual} {above}");
}

/// Your offer out to `n` recruits at one position, each easy to please and
/// nobody else after him.
fn offered(w: &mut World, n: usize) -> Vec<usize> {
    let men: Vec<usize> = open(w).into_iter().take(n).collect();
    let pos = w.people[men[0]].player.position;
    for &i in &men {
        let p = &mut w.people[i];
        p.player.position = pos;
        p.cal.offers.clear();
        p.cal.early_offers.clear();
        p.cal.commit_timing = Some(CommitTiming::Late);
        p.bg.gpa = 3.4;
        let id = p.player.id;
        desk::add(w, id).unwrap();
        desk::offer(w, id).unwrap();
    }
    men
}

/// He gave his word to one of the biggest names, and has no doubts.
fn settled_elsewhere(w: &mut World, mine: usize, i: usize) {
    let (a, _) = rivals(w, mine);
    let p = &mut w.people[i];
    p.player.personality.traits.loyalty = 20;
    p.cal.offers.push(a);
    p.cal.commit = Some((a, w.today, false));
    let race = desk::race_at(w, i);
    assert_eq!(race[0].0, a, "{race:?}");
}

#[test]
fn your_date_holds_his_place_and_nobody_elses_yes_takes_it() {
    let (mut w, mine) = seat();
    let men = offered(&mut w, 2);
    let ids: Vec<u32> = men.iter().map(|&i| w.people[i].player.id).collect();
    if w.people[men[0]].cal.commit.is_some() || w.people[men[1]].cal.commit.is_some() {
        panic!("they said yes at once: the test needs two who wait");
    }
    let by = w.today.add(9);
    let said = yours::set(&mut w, ids[0], by, yours::Ask::Place).unwrap();
    assert!(said.contains("until"), "{said}");
    assert!(yours::set(&mut w, ids[0], by, yours::Ask::Place).is_err(), "one date a man");
    assert_eq!(yours::held(&w, mine).all, 1);
    // The class down to one place: his.
    let open = counts::places_left(&w, mine).open;
    let pos = w.people[men[0]].player.position;
    let class = rec::next_class(&w);
    let fill: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool
                && p.class_of == class
                && p.cal.commit.is_none()
                && p.player.position != pos
                && !men.contains(&i)
        })
        .take(open - 1)
        .collect();
    let d = w.today;
    for &i in &fill {
        w.people[i].cal.commit = Some((mine, d, false));
    }
    assert_eq!(counts::places_left(&w, mine).open, 1);
    assert_eq!(desk::no_place_for(&w, mine, ids[1]), Some(NoPlace::Held), "the other man waits on your date");
    assert_eq!(desk::no_place_for(&w, mine, ids[0]), None, "the place is his");
    let room = desk::class_room(&w, mine);
    assert_eq!((room.get(&ids[0]), room.get(&ids[1])), (Some(&true), Some(&false)));
    let words = desk::no_place_words(&w, mine, ids[1]).unwrap();
    assert!(words.contains(&w.people[men[0]].name) && words.contains("held for"), "{words}");
    // Once the day is over the place is open again for the next man.
    yours::take_off(&mut w, ids[0]).unwrap();
    assert_ne!(desk::no_place_for(&w, mine, ids[1]), Some(NoPlace::Held));
}

#[test]
fn your_date_passes_and_the_offer_goes_without_a_broken_word() {
    let (mut w, mine) = seat();
    let men = offered(&mut w, 1);
    let (i, id) = (men[0], w.people[men[0]].player.id);
    // Another school is far ahead with him.
    settled_elsewhere(&mut w, mine, i);
    let by = w.today.add(8);
    yours::set(&mut w, id, by, yours::Ask::Place).unwrap();
    evenings(&mut w, by);
    let x = *yours::last(&w, id).unwrap();
    assert_eq!(x.state, State::Gone(by), "{:?}", yours::weigh(&w, i, &x));
    assert!(!desk::offered_here(&w, id));
    let t = w.front_office.college.board.iter().find(|t| t.id == id).expect("he stays on your board");
    assert!(t.pulled.is_none(), "the day was agreed: no pulled offer");
    assert!(!w.people[i].cal.offers.contains(&mine));
    assert_eq!(w.deadlines.name(x.coach), (1.0, 0.0), "you did what you said");
    // Offering him again a week later says you didn't mean it.
    w.people[i].cal.commit = None;
    desk::offer(&mut w, id).unwrap();
    assert!(w.deadlines.name(x.coach).1 > 0.0);
}

/// Why a recruit chose another school names the day that decided it: yours
/// when your offer had run out with it, theirs when it hurried him.
#[test]
fn the_reason_you_lost_him_names_the_date() {
    use crate::world::front_office::signing_day::{self as sd, Kind};
    let (mut w, mine) = seat();
    let i = offered(&mut w, 1)[0];
    let id = w.people[i].player.id;
    settled_elsewhere(&mut w, mine, i);
    let by = w.today.add(8);
    yours::set(&mut w, id, by, yours::Ask::Place).unwrap();
    evenings(&mut w, by);
    w.people[i].cal.commit = None;
    let (to, _) = rivals(&w, mine);
    let d = w.today;
    rec::commit_now(&mut w, i, to, d, false);
    let l = sd::loss_to(&w, id, to).expect("you were after him");
    assert_eq!(l.kind, Kind::Dated, "{}", l.why);
    let told = w.deadlines.told(id, by).expect("why he let it pass");
    assert!(l.why.contains(told) && l.why.contains(&date_words(by)), "{}", l.why);
    // An offer of yours since then is one he turned down.
    let next = rivals(&w, mine).1;
    desk::offer(&mut w, id).unwrap();
    rec::commit_now(&mut w, i, next, d, false);
    assert_ne!(sd::loss_to(&w, id, next).unwrap().kind, Kind::Dated);

    // Another school's day made him choose before he was ready.
    let (mut w, mine) = seat();
    let (_, j, x) = raced_beside(&mut w, mine, true, &[mine], |r| r.yes() && r.lead < 0.6 * r.bar);
    w.deadlines.put(x);
    evenings(&mut w, x.by);
    let l = sd::loss_to(&w, x.id, j).expect("he held your offer");
    assert_eq!(l.kind, Kind::Race);
    assert!(l.why.ends_with(&format!("Its date of {} hurried his choice.", date_words(x.by))), "{}", l.why);
}

#[test]
fn moving_a_date_asked_or_not_and_taking_it_back() {
    let (mut w, _) = seat();
    let men = offered(&mut w, 1);
    let id = w.people[men[0]].player.id;
    let by = w.today.add(8);
    let coach = |w: &World| yours::last(w, id).unwrap().coach;
    yours::set(&mut w, id, by, yours::Ask::Place).unwrap();
    assert!(yours::extend(&mut w, id, by).is_err(), "a later day");
    yours::extend(&mut w, id, by.add(7)).unwrap();
    let c = coach(&w);
    let unasked = w.deadlines.name(c).1;
    assert!(unasked > 0.0, "people learn your days move");
    // He asks: the week more costs nothing.
    let k = w.deadlines.dates.iter().position(|x| x.id == id).unwrap();
    w.deadlines.dates[k].more = 0;
    w.deadlines.dates[k].asked = Some(w.today);
    assert!(yours::waits(&w, &w.deadlines.dates[k]));
    yours::extend(&mut w, id, by.add(14)).unwrap();
    assert_eq!(w.deadlines.name(c).1, unasked);
    yours::take_off(&mut w, id).unwrap();
    assert!(yours::open(&w, id).is_none() && desk::offered_here(&w, id), "the offer stands without it");
    assert!(w.deadlines.name(c).1 > unasked);
    // Pulled before the day: worth nothing.
    yours::set(&mut w, id, by, yours::Ask::Place).unwrap();
    let before = w.deadlines.name(c).1;
    desk::pull(&mut w, id).unwrap();
    assert!(w.deadlines.name(c).1 >= before + 1.0);
    assert!(yours::open(&w, id).is_none());
}

#[test]
fn a_bigger_number_until_a_day_goes_back_to_what_it_was() {
    let (mut w, mine) = seat();
    w.programs[mine].collective.budget = 40.0e6;
    let men = offered(&mut w, 1);
    let (i, id) = (men[0], w.people[men[0]].player.id);
    settled_elsewhere(&mut w, mine, i);
    desk::set_promise(&mut w, id, Some(1_000.0), None).unwrap();
    let was = desk::numbers(&w, id);
    let by = w.today.add(8);
    let low = yours::Ask::More { money: Some((Some(500.0), None)), promise: None };
    assert!(yours::set(&mut w, id, by, low).is_err(), "less isn't more");
    assert_eq!(desk::numbers(&w, id), was);
    let more = yours::Ask::More { money: Some((Some(2_000.0), None)), promise: None };
    let read = yours::preview(&w, id, by, more).unwrap();
    assert!(!read.words.is_empty() && !read.bad.is_empty(), "{read:?}");
    yours::set(&mut w, id, by, more).unwrap();
    assert_eq!(desk::numbers(&w, id).0, Some(2_000.0));
    assert!(
        matches!(yours::open(&w, id).unwrap().ends, Ends::Extra(Extra { back: Some(b), promise: false }) if b == was)
    );
    evenings(&mut w, by);
    assert!(matches!(yours::last(&w, id).unwrap().state, State::Gone(_)));
    assert_eq!(desk::numbers(&w, id), was, "the number goes back");
    assert!(desk::offered_here(&w, id), "and the offer stands");
}

#[test]
fn a_number_you_cut_while_the_day_ran_stays_cut() {
    let (mut w, mine) = seat();
    w.programs[mine].collective.budget = 40.0e6;
    let men = offered(&mut w, 1);
    let (i, id) = (men[0], w.people[men[0]].player.id);
    settled_elsewhere(&mut w, mine, i);
    desk::set_promise(&mut w, id, Some(1_000.0), None).unwrap();
    let was = desk::numbers(&w, id);
    let by = w.today.add(8);
    yours::set(&mut w, id, by, yours::Ask::More { money: Some((Some(2_000.0), None)), promise: None }).unwrap();
    let x = *yours::open(&w, id).unwrap();
    assert_eq!(yours::falls_to(&w, &x), Some(was), "the bigger number goes back to it");
    desk::set_promise(&mut w, id, Some(400.0), None).unwrap();
    assert_eq!(yours::falls_to(&w, &x), None, "under it there is nothing to fall back to");
    evenings(&mut w, by);
    assert!(matches!(yours::last(&w, id).unwrap().state, State::Gone(_)));
    assert_eq!(desk::numbers(&w, id).0, Some(400.0), "the old number doesn't come back over it");
}

#[test]
fn two_things_on_a_day_are_two() {
    let on = |back, promise| Ends::Extra(Extra { back, promise });
    let both = on(Some((Some(1_000.0), None)), true);
    assert_eq!((yours::what(&both), yours::is(&both)), ("the bigger number and your promise", "are"));
    for one in [Ends::Place, on(None, true), on(Some((None, None)), false)] {
        assert_eq!(yours::is(&one), "is", "{}", yours::what(&one));
    }
}
