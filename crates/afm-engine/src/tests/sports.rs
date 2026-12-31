//! A high schooler's other sports are one decision (`training/sports.rs`):
//! the track meets time the boys listed at track and nobody else, a sport
//! he plays he keeps, an athlete keeps the sport he came from, and a file
//! from before takes what it had already shown.

use crate::attributes::Attr;
use crate::calendar::Date;
use crate::training::sports::{self, Sport, Sports};
use crate::world::times::{self, At, Event, Time, Timed};
use crate::world::{Stage, World};

/// The tiny college seat with a crowd of high school classes.
fn seat() -> World {
    let mut w = super::legacy::seat("college");
    for age in [17, 17, 16, 16, 15, 14] {
        w.add_class_aged(age);
    }
    w
}

fn ran(w: &World, id: u32) -> bool {
    w.times.of(id).iter().any(|t| matches!(t.at, At::Meet | At::StateMeet))
}

/// A whole spring of meets, from the first Saturday to the state meets.
fn spring(w: &mut World, y: i32) {
    let (first, _, state) = times::track_dates(y);
    let mut d = first;
    while d <= state {
        w.today = d;
        times::day(w, d);
        d = d.add(7);
    }
}

#[test]
fn each_season_holds_one_sport() {
    use Sport::*;
    for winter in [None, Some(Basketball), Some(Wrestling)] {
        for spring in [None, Some(Track), Some(Throws), Some(Baseball)] {
            let s = Sports::of(winter, spring);
            assert!(s.decided() && s.winter() == winter && s.spring() == spring);
        }
    }
    assert!(!Sports::default().decided());
    // A sport given in the other's season is no sport of that season.
    assert_eq!(Sports::of(Some(Track), Some(Wrestling)).all().count(), 0);
    let both = Sports::of(Some(Basketball), Some(Baseball));
    assert_eq!(both.words().as_deref(), Some("basketball and baseball"));
    assert_eq!(both.does().as_deref(), Some("plays basketball and plays baseball"));
    // Late February belongs to the winter's sport until its season ends.
    assert_eq!(both.now(Date::ymd(2027, 2, 25)), Some(Basketball));
    assert_eq!(both.now(Date::ymd(2027, 3, 20)), Some(Baseball));
    assert_eq!(both.now(Date::ymd(2027, 7, 1)), None);
}

#[test]
fn the_meets_time_the_boys_listed_at_track_and_nobody_else() {
    let mut w = seat();
    let y = w.dates.season;
    spring(&mut w, y);
    let (mut track, mut other) = (0, 0);
    for p in w.people.iter().filter(|p| p.stage == Stage::HighSchool) {
        assert!(p.sports.decided());
        assert_eq!(p.sports.plays(Sport::Track), ran(&w, p.player.id), "{} {:?}", p.name, p.sports);
        track += p.sports.plays(Sport::Track) as usize;
        other += p.sports.all().any(|s| s != Sport::Track) as usize;
    }
    assert!(track > 20 && other > 20, "{track} at track, {other} at others");
}

#[test]
fn a_summer_only_adds_and_a_load_changes_nothing() {
    let mut w = seat();
    let before: Vec<Sports> = w.people.iter().map(|p| p.sports).collect();
    // A year on, every boy is faster, stronger and longer.
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool) {
        for a in [crate::Attr::Speed, crate::Attr::Acceleration, crate::Attr::Strength] {
            p.player.attributes.set(a, (p.player.attributes.get(a) + 12.0).min(99.0));
        }
    }
    sports::summer(&mut w);
    let mut added = 0;
    for (p, b) in w.people.iter().zip(&before).filter(|(p, _)| p.stage == Stage::HighSchool) {
        assert!(b.all().all(|s| p.sports.plays(s)), "{:?} to {:?}", b, p.sports);
        added += (p.sports != *b) as usize;
    }
    assert!(added > 0, "nobody grew into a sport");
    // Through a file: the same boys, the same sports.
    let bytes = rmp_serde::to_vec_named(&w.people).unwrap();
    let back: Vec<crate::world::Person> = crate::save::from_bytes(&bytes).unwrap();
    assert!(w.people.iter().zip(&back).all(|(a, b)| a.sports == b.sports));
}

#[test]
fn an_athlete_keeps_the_sport_he_came_from() {
    let mut w = seat();
    let h = w.people.iter().find(|p| p.stage == Stage::HighSchool).unwrap().hs;
    let class_of = w.dates.season + 2;
    for (k, s) in crate::world::scouting::own::SPORTS.iter().enumerate() {
        let eth = w.people[0].ethnicity;
        let i = w.add_athlete(h, "Lee Moss", eth, class_of, 900 + k as u64, s.1, s.2, 1.0, s.3);
        assert!(w.people[i].sports.decided());
        assert!(s.3.is_none_or(|x| w.people[i].sports.plays(x)), "{}: {:?}", s.0, w.people[i].sports);
    }
}

#[test]
fn an_old_file_keeps_what_it_had_shown() {
    let mut w = seat();
    let y = w.dates.season;
    // The day after the state meets, as the old build left them: runners
    // of the meets' own choosing, nothing kept on the boys.
    let day = times::track_dates(y).2.add(1);
    w.today = day;
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).collect();
    for (k, &i) in kids.iter().enumerate() {
        w.people[i].sports = Sports::default();
        // Every other boy strong enough that the old listing had wrestlers.
        if k % 2 == 0 {
            let him = &mut w.people[i].player;
            him.body.weight = 205.0;
            him.attributes.set(Attr::Strength, 62.0);
            him.attributes.set(Attr::Speed, 55.0);
        }
        if k % 3 == 0 {
            let time =
                Time { event: Event::M100, timed: Timed::Fat, secs: 11.4, date: day.add(-30), at: At::Meet, lb: 180 };
            w.times.by_id.entry(w.people[i].player.id).or_default().push(time);
        }
    }
    sports::after_load(&mut w);
    let mut kept = [0; 3];
    for &i in &kids {
        let p = &w.people[i];
        assert!(p.sports.decided());
        // A freshman to be hasn't had a spring yet: his listing stands.
        if p.class_of - 3 <= y {
            assert_eq!(p.sports.plays(Sport::Track), ran(&w, p.player.id), "{:?}", p.sports);
        }
        kept[0] += p.sports.winter().is_some() as usize;
        kept[1] += p.sports.plays(Sport::Throws) as usize;
        kept[2] += (p.sports.winter().is_some() && p.sports.plays(Sport::Track)) as usize;
    }
    assert!(kept.iter().all(|&n| n > 0), "winter, shot, both: {kept:?}");
    // Read again it changes nothing.
    let was: Vec<Sports> = w.people.iter().map(|p| p.sports).collect();
    sports::after_load(&mut w);
    assert!(w.people.iter().zip(&was).all(|(p, s)| p.sports == *s));
}
