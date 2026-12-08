//! Coach life lane CL3 (`world/folk/dating.rs`, `docs/design/coach-life.md`):
//! meeting someone and dating. A class of couples on the weekly step against
//! Rosenfeld's, who you meet by your evenings, a date in the evening pool,
//! cancelling, where it's going, a move, grief, and the talk's reads of her.
//! On the tiny seat worlds, so the quick check runs it.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::rng::Rng;
use crate::world::World;
use crate::world::folk::dating::{self, Stage};
use crate::world::folk::persona::{Them, home, makeup};
use crate::world::folk::scene::{self, Kind};
use crate::world::folk::you::{self, Night};
use crate::world::folk::your_people::{self as yp, Met, Saw, Work as Job};
use crate::world::scouting::film::time::Work;

fn spring(w: &World) -> Date {
    Date::ymd(w.year, 3, 10).on_or_after(Weekday::Mon)
}

fn single(w: &mut World) {
    let p = &mut w.career.as_mut().unwrap().you.profile;
    p.status = "Single".into();
    p.spouse.clear();
    p.children.clear();
    p.children_she.clear();
    yp::redraw(w);
}

fn work(w: &mut World, k: Work) {
    w.scouting.film.work = k;
    w.scouting.film.week_work = None;
}

fn day(w: &mut World, d: Date) {
    w.today = d;
    w.played = 0;
    you::dawn(w, d);
    you::night(w, d);
}

fn night_on(w: &World, d: Date) -> Option<Night> {
    w.career.as_ref().unwrap().life.nights.iter().find(|x| x.0 == d).map(|x| x.1)
}

fn seeing(w: &World) -> &dating::Seeing {
    dating::seeing(w).expect("someone you're seeing")
}

fn set(w: &mut World, f: impl FnOnce(&mut dating::Seeing)) {
    f(w.career.as_mut().unwrap().people.seeing.as_mut().unwrap());
}

/// Meets someone and asks her out, with her answer forced to yes.
fn asked_out(w: &mut World, d: Date) -> u32 {
    w.today = d;
    let id = dating::meet_by(w, d, Met::Friends).expect("met");
    set(w, |s| s.feel = 0.6);
    scene::open(w, id).expect("it opens");
    scene::answer(w, id, 870).unwrap();
    id
}

/// A class of new couples on the game's own steps, with an ordinary
/// coach: a date a week, one in eight lost to the job. Rosenfeld (How
/// Couples Meet and Stay Together): about 60% of new couples split inside a
/// year, and the risk falls with every year together.
#[test]
fn a_class_of_couples_ends_like_real_ones() {
    let mut r = Rng::new(17);
    let n = 20_000;
    let (mut yes, mut second, mut past3, mut ended_year, mut year_old, mut ended_next) = (0, 0, 0, 0, 0, 0);
    for _ in 0..n {
        let fit = (dating::FIT_MEAN + dating::FIT_SD * r.normal(0.0, 1.0)).clamp(0.02, 0.98) as f32;
        let mut feel = dating::first_feel(fit, 0.05 * r.normal(0.0, 1.0));
        if feel < dating::FIRST_YES {
            continue;
        }
        yes += 1;
        let (mut dates, mut ended) = (0, None);
        for week in 0..156 {
            if r.chance(0.12) {
                feel = (feel - dating::CALLED_COST).max(0.0);
            } else {
                feel = dating::date_feel(feel, fit, dates == 0, 0.02, 0.05 * r.normal(0.0, 1.0));
                dates += 1;
                if dates == 1 && feel < dating::SECOND_YES {
                    ended = Some(week);
                    break;
                }
            }
            feel = dating::week_feel(feel, fit, 0, 0.5, 0.03 * r.normal(0.0, 1.0));
            let u = r.next();
            if (feel < dating::KEEP && u < 0.5)
                || u < dating::fade(week, feel) + if feel < dating::KEEP { 0.5 } else { 0.0 }
            {
                ended = Some(week);
                break;
            }
        }
        if dates >= 2 {
            second += 1;
        }
        if dates >= 3 {
            past3 += 1;
            if ended.is_some_and(|x| x < 52) {
                ended_year += 1;
            } else {
                year_old += 1;
                if ended.is_some_and(|x| x < 104) {
                    ended_next += 1;
                }
            }
        }
    }
    let second = second as f64 / yes as f64;
    let year = ended_year as f64 / past3 as f64;
    let next = ended_next as f64 / year_old as f64;
    eprintln!("second date {second:.2}, ended inside a year {year:.2}, ended in the second year {next:.2}");
    assert!((0.5..0.68).contains(&second), "about half to two thirds get a second date: {second:.2}");
    assert!((0.5..0.66).contains(&year), "most end inside a year (Rosenfeld: about 60%): {year:.2}");
    assert!((0.12..0.35).contains(&next), "far fewer the next: {next:.2}");
    assert!(next < year / 2.0, "the risk falls with time together");
}

/// Who you meet: nobody while you have someone, and more on free evenings
/// than at the office every night.
#[test]
fn you_meet_people_on_free_evenings() {
    let count = |k: Work| {
        let mut w = seat("college");
        single(&mut w);
        work(&mut w, k);
        let start = spring(&w);
        let mut met = 0;
        for i in 0..365 {
            let d = start.add(i);
            day(&mut w, d);
            if let Some(s) = dating::seeing(&w) {
                assert_eq!(s.stage, Stage::Met);
                met += 1;
                let id = w.folk.scenes.iter().rev().find(|x| x.kind == Kind::Date && !x.done).map(|x| x.id).unwrap();
                scene::open(&mut w, id);
                scene::answer(&mut w, id, 871).unwrap();
                assert!(dating::seeing(&w).is_none(), "let go");
            }
        }
        met
    };
    let free = count(Work::Cruising);
    let office = count(Work::Junkie);
    eprintln!("met in a year: {free} with free evenings, {office} at the office");
    assert!((1..=12).contains(&free), "a few a year: {free}");
    assert!(free > office, "the office costs you the evenings people are met on: {free} {office}");
    // Nobody while you have someone.
    let mut w = seat("college");
    let p = &mut w.career.as_mut().unwrap().you.profile;
    p.status = "Married".into();
    yp::redraw(&mut w);
    assert!(!dating::looking(&w, w.today));
}

/// A first date: asked out, it takes a free evening, it's a scene, and she
/// remembers it; the next is planned and you're dating.
#[test]
fn a_first_date_takes_a_free_evening_and_she_remembers() {
    let mut w = seat("college");
    single(&mut w);
    work(&mut w, Work::Steady);
    let d = spring(&w);
    asked_out(&mut w, d);
    let s = seeing(&w);
    assert_eq!(s.stage, Stage::Asked);
    let next = s.next.expect("a first date planned");
    assert!(next > d && d.days_to(next) <= 10, "{next:?}");
    assert!(you::free_night(&w, next), "on a free night");
    for k in 1..=d.days_to(next) {
        let x = d.add(k);
        w.today = x;
        w.played = 0;
        you::dawn(&mut w, x);
        if x == next {
            let id = w.folk.scenes.iter().find(|s| s.kind == Kind::Date && s.b == dating::DATE && s.date == x);
            let id = id.expect("the first date is a scene").id;
            set(&mut w, |s| s.fit = 0.9);
            scene::open(&mut w, id).expect("opens");
            scene::answer(&mut w, id, 860).unwrap();
        }
        you::night(&mut w, x);
    }
    assert_eq!(night_on(&w, next), Some(Night::Date), "a night out");
    let s = seeing(&w);
    assert_eq!((s.stage, s.dates, s.last), (Stage::Dating, 1, Some(next)));
    assert!(s.her.memory.iter().any(|m| m.saw == Saw::Date), "she remembers the first date");
    assert!(s.next.is_some_and(|n| n.days_to(next) <= -5), "the next one planned");
    assert_eq!(yp::status(&w), "Dating");
}

/// In a week that owes late nights a date takes one (five hours off the
/// week's film), and you can cancel to keep it: she notices.
#[test]
fn a_date_costs_a_late_night_and_cancelling_costs_her() {
    let mut w = seat("college");
    single(&mut w);
    work(&mut w, Work::Junkie);
    let d = spring(&w);
    asked_out(&mut w, d);
    let next = seeing(&w).next.unwrap();
    let mon = crate::world::scouting::film::time::monday(next);
    assert!(you::date_costs(&w, next), "a film junkie's week owes late nights");
    assert_eq!(you::freed_hours(&w, mon), you::NIGHT_HOURS, "the date takes a late night's hours");
    // Cancel it from the scene.
    for k in 1..=d.days_to(next) {
        let x = d.add(k);
        w.today = x;
        w.played = 0;
        you::dawn(&mut w, x);
        if x == next {
            let feel = seeing(&w).feel;
            let id = w.folk.scenes.iter().find(|s| s.kind == Kind::Date && s.b == dating::DATE).unwrap().id;
            let open = scene::open(&mut w, id).unwrap();
            assert!(scene::options(&open).iter().any(|p| p.code == 864), "cancel is on the table");
            scene::answer(&mut w, id, 864).unwrap();
            assert!(seeing(&w).feel < feel, "she notices");
        }
        you::night(&mut w, x);
    }
    assert_eq!(night_on(&w, next), Some(Night::Office), "the night went to the office");
    let s = seeing(&w);
    assert_eq!((s.dates, s.cancelled), (0, 1));
    assert!(s.her.memory.iter().any(|m| m.saw == Saw::Cancelled), "she remembers");
    assert_eq!(you::freed_hours(&w, mon), 0.0, "no date, no hours off");
    // A light week owes nothing: a date there is free.
    work(&mut w, Work::Cruising);
    assert!(!you::date_costs(&w, next));
}

/// She asks where it's going: yes makes you a couple; not ready twice and
/// she's gone, on your record.
#[test]
fn where_its_going() {
    for answer in [866u32, 867] {
        let mut w = seat("college");
        single(&mut w);
        let d = spring(&w);
        asked_out(&mut w, d.add(-90));
        set(&mut w, |s| {
            s.stage = Stage::Dating;
            s.dates = 8;
            s.feel = 0.85;
            s.fit = 0.85;
            s.last = Some(d.add(-3));
        });
        let mut id = None;
        for k in 0..30 {
            let sun = d.add(7 * k).on_or_after(Weekday::Sun);
            w.today = sun;
            set(&mut w, |s| s.last = Some(sun.add(-2)));
            dating::week(&mut w, sun);
            if let Some(s) = w.folk.scenes.iter().find(|s| s.kind == Kind::Date && s.b == dating::ASKS && !s.done) {
                id = Some(s.id);
                break;
            }
        }
        let id = id.expect("she asks");
        scene::open(&mut w, id).unwrap();
        scene::answer(&mut w, id, answer).unwrap();
        if answer == 866 {
            assert_eq!(seeing(&w).stage, Stage::Together);
            assert_eq!(yp::status(&w), "In a relationship");
        } else {
            assert_eq!(seeing(&w).not_ready, 1);
            set(&mut w, |s| s.asked = None);
            let mut again = None;
            for k in 0..60 {
                let sun = w.today.add(7 * (k + 6)).on_or_after(Weekday::Sun);
                set(&mut w, |s| {
                    s.feel = 0.85;
                    s.last = Some(sun.add(-2));
                });
                w.today = sun;
                dating::week(&mut w, sun);
                if let Some(s) = w.folk.scenes.iter().find(|s| s.kind == Kind::Date && s.b == dating::ASKS && !s.done) {
                    again = Some(s.id);
                    break;
                }
            }
            let again = again.expect("she asks again");
            scene::open(&mut w, again).unwrap();
            scene::answer(&mut w, again, 867).unwrap();
            assert!(dating::seeing(&w).is_none(), "she's gone");
            let last = dating::dated(&w).last().expect("on your record");
            assert!(!last.by_you && last.why.contains("wasn't going to wait"), "{}", last.why);
        }
    }
}

/// A job somewhere else: early on it ends; together, she decides.
#[test]
fn a_move_ends_it_early_and_together_she_decides() {
    let mut w = seat("college");
    single(&mut w);
    let d = spring(&w);
    asked_out(&mut w, d);
    set(&mut w, |s| s.stage = Stage::Dating);
    dating::moved(&mut w, d.add(10), Some(3));
    assert!(dating::seeing(&w).is_none());
    assert!(dating::dated(&w).last().unwrap().why.contains("when you took the job"));
    // Together, warm and with work that travels: she comes nearly always;
    // cold and rooted: she nearly never does.
    let mut came = [0, 0];
    for (k, (feel, stay)) in [(0.95f32, 0.1f32), (0.1, 0.9)].into_iter().enumerate() {
        for t in 0..20 {
            let mut w = seat("college");
            single(&mut w);
            let x = d.add(40 + t);
            asked_out(&mut w, x.add(-200));
            set(&mut w, |s| {
                s.stage = Stage::Together;
                s.together = Some(x.add(-100));
                s.feel = feel;
                s.her.wants.stay = stay;
                s.her.work = Some(Job::Nurse);
            });
            dating::moved(&mut w, x, Some(3));
            if dating::seeing(&w).is_some() {
                came[k] += 1;
                assert!(seeing(&w).her.memory.iter().any(|m| matches!(m.saw, Saw::Moved(3))));
            }
        }
    }
    assert!(came[0] >= 14 && came[1] <= 3, "{came:?}");
}

/// A loss or a divorce: nobody new for a while.
#[test]
fn nobody_new_while_grieving() {
    let mut w = seat("college");
    let p = &mut w.career.as_mut().unwrap().you.profile;
    p.status = "Widowed".into();
    p.children.clear();
    yp::redraw(&mut w);
    let ended = yp::people(&w).unwrap().formers[0].ended;
    assert!(!dating::looking(&w, ended.add(100)), "a hundred days after");
    assert!(dating::looking(&w, ended.add(400)), "a year on");
}

/// The talk reads her: her own makeup, how she feels as her trust, her life
/// from what is stored, and what she remembers.
#[test]
fn the_talk_reads_her() {
    let mut w = seat("college");
    single(&mut w);
    let d = spring(&w);
    asked_out(&mut w, d);
    let x = seeing(&w).clone();
    let her = Them::Drawn(crate::world::folk::persona::wants::Kind::Partner, x.key);
    assert_eq!(makeup::makeup(&w, her), x.her.makeup);
    assert!((makeup::trust(&w, her) - f64::from(x.feel)).abs() < 1e-6);
    assert_eq!(dating::name(&w, her).as_deref(), Some(x.her.first.as_str()));
    let bits = home::bits(&w, her);
    assert!(bits.iter().any(|b| b.words.contains("grew up in")), "{bits:?}");
    yp::remember(&mut w, d, Saw::Cancelled);
    let wants = crate::world::folk::persona::wanting::wants(&w, her);
    let items = crate::world::folk::persona::talk::items::items(&w, her, &wants);
    assert!(items.iter().any(|(_, t)| t.contains("a moment she keeps") && t.contains("cancelled")), "{items:?}");
    // What a line does lands on how she feels, inside the date's caps.
    let id = w.folk.scenes.iter().find(|s| s.kind == Kind::Date).unwrap().id;
    let before = seeing(&w).feel;
    dating::after_talk(&mut w, id, 0.5);
    assert!((seeing(&w).feel - before - dating::LINE_UP).abs() < 1e-6, "held to the best choice");
}
