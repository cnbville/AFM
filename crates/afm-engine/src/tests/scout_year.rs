//! The NFL scouting year on its real days (`docs/design/nfl-ground.md`,
//! lane NF1): looks land from May to the deadline on their own days, two
//! classes sit side by side, and a look keeps the man who took it.

use std::collections::{BTreeMap, HashSet};

use super::assignments::{empty, seniors, you};
use crate::calendar::{Date, Weekday};
use crate::world::pro::scout_year;
use crate::world::pro::scouts::{self, FORMER, GM, Look, LookKind as K, Role};
use crate::world::scouting::{dept, public, readers};
use crate::world::seat::Job;
use crate::world::{Stage, World};

fn play(w: &mut World, from: Date, to: Date) {
    let mut d = from;
    while d <= to {
        w.today = d;
        if w.seat.is_some() {
            dept::day(w, d);
        }
        scout_year::day(w, d);
        d = d.add(1);
    }
}

fn world() -> World {
    let mut w = empty();
    seniors(&mut w, 600);
    w.options.scale = 1.0;
    w
}

fn days(w: &World, kind: K) -> BTreeMap<Date, usize> {
    let mut v = BTreeMap::new();
    for l in w.clubs.iter().flat_map(|c| c.files.values().flatten()).filter(|l| l.kind == kind) {
        *v.entry(l.date).or_insert(0) += 1;
    }
    v
}

#[test]
fn a_falls_looks_land_on_their_own_days_at_every_club() {
    let mut w = world();
    let y = w.year;
    play(&mut w, Date::ymd(y, 5, 1), Date::ymd(y, 12, 31));
    let film = days(&w, K::Film);
    assert!(film.keys().all(|d| matches!(d.month(), 5..=7)), "summer film from the meetings to July");
    assert!(!film.keys().any(|d| d.month() == 7 && d.day() < 20), "the scouts' break in July");
    let calls = days(&w, K::School);
    let (from, to) = scout_year::calls(y);
    assert!(calls.len() > 60, "calls on {} days", calls.len());
    assert!(calls.keys().all(|&d| d >= from && d <= to));
    let most = calls.values().max().unwrap();
    assert!(most * 12 < calls.values().sum::<usize>(), "no one day holds the fall: {most}");
    for kind in [K::CrossCheck, K::Director] {
        let v = days(&w, kind);
        assert!(v.len() >= 25, "{kind:?} on {} days", v.len());
        assert!(v.keys().all(|d| matches!(d.month(), 11 | 12)));
    }
    assert!(film.keys().chain(calls.keys()).all(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun)));
    // The same work as a fall in one evening: 150 cross-checks and 60
    // second opinions, the director's 80, no man twice by one scout.
    for t in scouts::clubs(&w) {
        let c = &w.clubs[t];
        let n = |k: K| c.files.values().flatten().filter(|l| l.kind == k).count();
        let filed = c.files.len();
        assert_eq!(n(K::Director), 80.min(filed), "club {t}");
        assert_eq!(n(K::CrossCheck), 150.min(filed) + 60.min(filed), "club {t}");
        for f in c.files.values() {
            let who: Vec<u8> = f.iter().filter(|l| l.kind == K::CrossCheck).map(|l| l.who).collect();
            assert_eq!(who.len(), who.iter().collect::<HashSet<_>>().len(), "a second opinion is another man's");
        }
        let areas = c.files.values().flatten().filter(|l| l.kind == K::CrossCheck);
        let swapped = areas.filter(|l| c.scouts[l.who as usize].role == Role::Area).count();
        assert!((20..=30).contains(&swapped), "area scouts swap areas for half the second opinions: {swapped}");
    }
    // A save between two days carries on as if it had never been closed.
    let text = serde_json::to_string(&w.scouting.nfl_year).unwrap();
    let back: scout_year::ScoutYear = serde_json::from_str(&text).unwrap();
    assert_eq!(serde_json::to_string(&back).unwrap(), text);
}

#[test]
fn a_save_that_missed_the_summer_picks_the_year_up_on_its_days() {
    let mut a = world();
    let y = a.year;
    play(&mut a, Date::ymd(y, 5, 1), Date::ymd(y, 11, 30));
    let mut b = world();
    play(&mut b, Date::ymd(y, 10, 14), Date::ymd(y, 11, 30));
    assert_eq!(days(&a, K::School), days(&b, K::School), "every call has its own day either way");
    // A save whose clubs filed their fall already has it done once.
    let mut c = world();
    scouts::staff(&mut c, false, y + 1);
    let id = c.people.iter().find(|p| p.stage == Stage::College).unwrap().player.id;
    let t = scouts::clubs(&c)[0];
    c.clubs[t].files.insert(id, vec![Look { who: 1, kind: K::School, date: Date::ymd(y, 9, 9) }]);
    play(&mut c, Date::ymd(y, 12, 20), Date::ymd(y, 12, 31));
    assert_eq!(days(&c, K::School).values().sum::<usize>(), 1);
}

/// On the evening of the draft the year is over: it opened again for the
/// class just drafted, and a club that had already gone dark (the Browns,
/// 1995) hired a department it kept until it came back.
#[test]
fn draft_night_closes_the_year_until_the_next_class_opens() {
    let mut w = world();
    let y = w.year;
    let night = w.dates.draft[2].date;
    w.today = night;
    assert_eq!(scouts::coming_draft(&w), y);
    scouts::after_rush(&mut w);
    assert_eq!(scouts::coming_draft(&w), y + 1);
    let t = scouts::clubs(&w)[0];
    w.clubs[t].scouts.clear();
    scout_year::day(&mut w, night);
    assert!(!scout_year::open(&w) && w.clubs[t].scouts.is_empty(), "nothing opens on draft night");
    let opens = scout_year::opens(night);
    play(&mut w, night.add(1), opens.add(-1));
    assert!(!scout_year::open(&w) && w.clubs[t].scouts.is_empty());
    play(&mut w, opens, opens);
    assert!(scout_year::open(&w) && !w.clubs[t].scouts.is_empty(), "the next class opens in May");
}

#[test]
fn a_man_who_goes_back_to_school_keeps_his_file_and_your_reasons() {
    let mut w = world();
    let y = w.year;
    let t = scouts::clubs(&w)[3];
    w.start_career(&you(), Job::Nfl(t), 7);
    play(&mut w, Date::ymd(y, 5, 1), Date::ymd(y, 12, 1));
    // A junior your scout has on film, and a senior who turns pro.
    let k = w.clubs[t].scouts.iter().position(|s| s.role == Role::Area).unwrap();
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::College).collect();
    let (back, gone) = (men[0], men[1]);
    let ids = (w.people[back].player.id, w.people[gone].player.id);
    let look = Look { who: k as u8, kind: K::Film, date: Date::ymd(y, 11, 4) };
    w.clubs[t].files.insert(ids.0, vec![look]);
    w.clubs[t].files.insert(ids.1, vec![look]);
    w.people[back].class_of += 1;
    for &i in &men[1..] {
        w.people[i].stage = Stage::Pro;
    }
    let b = &mut w.scouting.board;
    b.for_year(y + 1);
    b.dnd = vec![(ids.0, "Soft against the run".into()), (ids.1, "Knee".into())];
    b.tiers = vec![(ids.0, 4)];
    let scout = w.clubs[t].scouts[k].clone();
    w.year = y + 1;
    scouts::after_rush(&mut w);
    assert_eq!(w.clubs[t].files.keys().copied().collect::<Vec<_>>(), vec![ids.0], "only his file stays");
    assert_eq!(w.scouting.board.dnd, vec![(ids.0, "Soft against the run".to_string())]);
    assert_eq!(w.scouting.board.tiers, vec![(ids.0, 4)]);
    // His scout leaves in the review: the look stays his.
    let before = w.clubs[t].scouts.clone();
    w.clubs[t].scouts[k] = scouts::hire(&mut crate::rng::Rng::new(9), y + 1, Role::Area, 0.6);
    scouts::settle(&mut w, t, &before);
    let l = w.clubs[t].files[&ids.0][0];
    assert!((FORMER..GM).contains(&l.who));
    assert_eq!(w.clubs[t].scout(l.who).map(|s| s.key), Some(scout.key));
    let (rds, looks, _) = readers::evidence(&w, readers::Staff::Club(t), ids.0);
    assert!(rds.iter().any(|r| r.name == scout.name && r.job.starts_with("Former")) && !looks.is_empty());
    // His old club cuts its department after him: his place is past its last
    // area scout, and his look still reads (the crash of 2026-12-25).
    let whole = w.clubs[t].scouts.clone();
    w.clubs[t].former[0].region = 9;
    w.clubs[t].former[0].contacts = 0.6;
    let mut areas = 0;
    w.clubs[t].scouts.retain(|s| {
        areas += (s.role == Role::Area) as usize;
        s.role != Role::Area || areas <= 5
    });
    let looks = w.clubs[t].files[&ids.0].clone();
    let ctx = scouts::Ctx::new(&w, &[back]);
    let read = scouts::read_src(&w, scouts::Src::Nfl(t), back, &looks, &ctx);
    assert!(read.grade.is_finite());
    w.clubs[t].scouts = whole;
    // He comes back: the look names his place again.
    let before = w.clubs[t].scouts.clone();
    w.clubs[t].scouts[k] = scout.clone();
    scouts::settle(&mut w, t, &before);
    assert_eq!(w.clubs[t].files[&ids.0][0].who, k as u8);
    assert!(w.clubs[t].former.is_empty());
}

/// The region his sources are in is the first his place covers, in every
/// size of department that has the place.
#[test]
fn an_area_scouts_sources_stay_in_one_region() {
    for areas in 5..=10usize {
        for place in 0..areas as u8 {
            assert_eq!(scouts::covers(place, areas)[0], scouts::first_region(place), "place {place} of {areas}");
        }
    }
}

#[test]
fn summer_film_and_the_fall_call_are_one_report() {
    let at = |who, kind, m, d| Look { who, kind, date: Date::ymd(2037, m, d) };
    let f = [at(4, K::Film, 6, 10), at(4, K::School, 9, 14), at(5, K::Film, 6, 11), at(4, K::Film, 2, 3)];
    assert!(scout_year::folded(&f[0], &f), "his own call follows");
    assert!(!scout_year::folded(&f[2], &f), "another man's call doesn't");
    assert!(!scout_year::folded(&f[1], &f) && !scout_year::folded(&f[3], &f));
}

#[test]
fn scouts_speak_to_seniors_and_five_underclassmen_a_school_names() {
    let mut w = world();
    let y = w.year;
    w.today = Date::ymd(y, 9, 10);
    let c = w.people.iter().find(|p| p.stage == Stage::College).and_then(|p| p.college).unwrap();
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::College).take(9).collect();
    for (k, &i) in men.iter().enumerate() {
        let p = &mut w.people[i];
        p.college = Some(c);
        p.class_of = if k == 0 { y + 1 - 4 } else { y + 1 - 3 };
        p.cal.draft_read = Some(crate::world::DraftRead { grade: 60.0, score: 60.0 - k as f64, round: 5 });
    }
    // Everyone else at the school is a senior.
    w.rebuild_rosters();
    assert!(public::may_speak(&w, men[0]), "a senior");
    let juniors: Vec<bool> = men[1..].iter().map(|&i| public::may_speak(&w, i)).collect();
    assert_eq!(juniors, [true, true, true, true, true, false, false, false]);
    w.people[men[8]].stage = Stage::Declared;
    assert!(public::may_speak(&w, men[8]), "declared");
}
