//! Life events for every player (people gap 10, `world/folk/life.rs`): men
//! at other schools live through the same events as yours; only the ones
//! away from home are homesick; the news pulls a man toward home in the
//! portal and on the recruiting trail for as long as it lasts; and you hear
//! of it only from your own men and through the coach who recruits a kid.

use super::legacy::seat;
use crate::calendar::{Date, Weekday};
use crate::same::Same;
use crate::world::background::HomeNews;
use crate::world::data::Division;
use crate::world::folk::life::{self, Event, Happening};
use crate::world::{Stage, World, recruiting, stay_read};

/// The words nobody outside should read about someone else's player.
const PRIVATE: [&str; 3] = ["seriously ill", "lost someone close", "is homesick"];

/// A college seat with nobody of your own, and a class of freshmen at
/// another school in the farthest corner from most of them.
fn elsewhere() -> (World, usize, Vec<usize>) {
    let mut w = seat("scholarship");
    let mine = w.seat.and_then(|s| s.program).unwrap();
    super::rosters::clear(&mut w, mine);
    let c = (0..w.programs.len()).find(|&j| j != mine && w.programs[j].division == Division::FBS).unwrap();
    for _ in 0..4 {
        w.add_class_aged(18);
    }
    let men: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).collect();
    let year = w.today.year();
    for &i in &men {
        let p = &mut w.people[i];
        p.stage = Stage::College;
        p.college = Some(c);
        p.class_of = year;
        w.programs[c].roster.push(i);
    }
    (w, c, men)
}

/// Every Thursday from today for `days` days.
fn weeks(w: &mut World, days: i32) {
    let start = w.today;
    for k in 0..days {
        w.today = start.add(k);
        if w.today.weekday() == Weekday::Thu {
            life::players_week(w, w.today);
        }
    }
}

#[test]
fn other_schools_players_live_too_and_you_never_hear() {
    let (mut w, _, men) = elsewhere();
    assert!(men.len() > 200, "{} men", men.len());
    let year = w.today.year();
    w.today = Date::ymd(year, 8, 1);
    let mail = w.career.as_ref().unwrap().desk.mails.len();
    weeks(&mut w, 140);
    let of = |e: Event| w.folk.life.events.iter().filter(|x| x.event == e).count();
    assert!(of(Event::Death) > 0 && of(Event::Homesick) > 0, "{:?}", w.folk.life.events);
    // Homesick at a real size: about one first-year man in ten a year, most
    // of it by Christmas.
    let new: std::collections::HashSet<u32> = men.iter().map(|&i| w.people[i].player.id).collect();
    let events = w.folk.life.events.iter();
    let homesick = events.filter(|x| x.event == Event::Homesick && new.contains(&x.id)).count();
    let share = homesick as f64 / men.len() as f64;
    assert!((0.03..0.2).contains(&share), "{share:.3} homesick in the first fall");
    for h in &w.folk.life.events {
        assert!(!h.told, "{h:?}");
    }
    // It shows in the men, not on their pages, in the sick list or your mail.
    let hit = men.iter().filter(|&&i| w.people[i].bg.news != HomeNews::None).count();
    assert!(hit > 0);
    assert!(men.iter().any(|&i| w.people[i].mood < 0.0));
    for &i in &men {
        let p = &w.people[i];
        assert!(!p.notes.iter().any(|n| PRIVATE.iter().any(|x| n.contains(x))), "{:?}", p.notes);
        assert!(life::known_event(&w, p.player.id).is_none());
    }
    for x in &w.folk.out {
        assert!(!PRIVATE.iter().any(|p| x.2.contains(p)), "{x:?}");
    }
    assert_eq!(w.career.as_ref().unwrap().desk.mails.len(), mail);
}

#[test]
fn a_boy_who_lives_at_home_is_never_homesick() {
    let mut w = seat("hs");
    for age in [14, 15, 16, 17] {
        w.add_class_aged(age);
    }
    for i in 0..w.people.len() {
        let hs = w.people[i].hs;
        w.people[i].home_state = w.high_schools[hs].state;
        assert_eq!(life::miles_from_home(&w, &w.people[i]), None);
    }
    w.today = Date::ymd(w.today.year(), 8, 1);
    weeks(&mut w, 300);
    let news = |n: HomeNews| w.people.iter().filter(|p| p.bg.news == n).count();
    assert_eq!(news(HomeNews::Homesick), 0);
    assert!(news(HomeNews::Death) > 0, "other schools' boys lose people too");
}

#[test]
fn news_from_home_lasts_as_long_as_it_weighs() {
    let (mut w, _, men) = elsewhere();
    let d = Date::ymd(w.today.year(), 9, 1);
    let bg = &mut w.people[men[0]].bg;
    bg.hear_from_home(HomeNews::ParentIll, d);
    // A smaller trouble doesn't take the place of a sick parent.
    bg.hear_from_home(HomeNews::Homesick, d.add(20));
    assert_eq!((bg.news, bg.news_on), (HomeNews::ParentIll, d));
    assert!(!bg.news_over(d.add(364)) && bg.news_over(d.add(365)));
    // Past its time the week's pass takes it off him.
    w.today = d.add(364);
    weeks(&mut w, 14);
    let bg = &w.people[men[0]].bg;
    assert!(bg.news == HomeNews::None || bg.news_on > d.add(300), "{:?} {:?}", bg.news, bg.news_on);
}

#[test]
fn it_pushes_a_man_far_from_home_and_holds_one_near_it() {
    let (mut w, _, men) = elsewhere();
    let i = men[0];
    w.people[i].family.own_wants.close_to_home = 1.0 / 6.0;
    let miles = |w: &World, j: usize| recruiting::home_miles(&w.high_schools, &w.people[i], &w.programs[j]);
    let by = |w: &World, far: bool| {
        (0..w.programs.len())
            .max_by(|&a, &b| {
                let o = miles(w, a).same_cmp(&miles(w, b));
                if far { o } else { o.reverse() }
            })
            .unwrap()
    };
    let (near, far) = (by(&w, false), by(&w, true));
    assert!(stay_read::from_home(&w, i).is_none());
    let mut read = |n: HomeNews, c: usize| {
        w.people[i].bg.news = n;
        w.people[i].college = Some(c);
        stay_read::from_home(&w, i).map_or(1.0, |x| x.1)
    };
    let (ill_far, ill_near) = (read(HomeNews::ParentIll, far), read(HomeNews::ParentIll, near));
    assert!(ill_far > 1.35 && ill_near < 0.95, "{ill_far} far, {ill_near} near");
    let (loss_far, loss_near) = (read(HomeNews::Death, far), read(HomeNews::Death, near));
    assert!(loss_far > 1.1 && loss_near < 1.0 && loss_far < ill_far, "{loss_far} far, {loss_near} near");
    assert!(read(HomeNews::Homesick, far) > 1.35 && read(HomeNews::Homesick, near) < 1.15);
    assert_eq!(read(HomeNews::JobLoss, far), 1.0);
}

#[test]
fn a_recruit_with_a_sick_parent_weighs_home_more() {
    let (mut w, _, men) = elsewhere();
    let i = men[0];
    w.people[i].stage = Stage::HighSchool;
    w.people[i].college = None;
    let plain = recruiting::reason_weights(&w, i);
    // An old line in his story is history, not a pull (before, a job lost at
    // 14 pulled him home at 18).
    w.people[i].bg.story.push("At 14, a parent lost a job.".into());
    assert_eq!(recruiting::reason_weights(&w, i), plain);
    let today = w.today;
    w.people[i].bg.hear_from_home(HomeNews::ParentIll, today);
    let ill = recruiting::reason_weights(&w, i);
    assert!(ill[0] > plain[0] && ill[2] > plain[2], "{plain:?} to {ill:?}");
}

#[test]
fn your_recruiter_hears_of_a_kid_on_your_board() {
    let (mut w, _, men) = elsewhere();
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let d = w.today;
    // A man on your staff who recruits every state: any coach will do.
    let coach = (0..w.coaches.len()).find(|&c| w.programs[mine].position_coaches.contains(&Some(c))).unwrap_or(0);
    w.programs[mine].position_coaches[0] = Some(coach);
    let kids: Vec<usize> = men.iter().copied().take(60).collect();
    let mut on = std::collections::HashSet::new();
    for &i in &kids {
        let p = &mut w.people[i];
        p.stage = Stage::HighSchool;
        p.college = None;
        on.insert(p.player.id);
        let id = p.player.id;
        w.folk.life.events.push(Happening { id, event: Event::ParentIll, date: d, told: false });
        life::staff_hears(&mut w, i, Event::ParentIll, d, &on);
    }
    let heard = w.folk.life.events.iter().filter(|h| h.told).count();
    assert!((5..40).contains(&heard), "{heard} of 60 heard");
    let memos: Vec<_> =
        w.career.as_ref().unwrap().desk.mails.iter().filter(|m| m.subject.starts_with("News from")).collect();
    assert!(!memos.is_empty() && memos[0].body[0].contains("seriously ill"), "{memos:?}");
    // A kid nobody at your place recruits: nothing.
    let i = men[70];
    let id = w.people[i].player.id;
    for k in 0..40 {
        w.folk.life.events.push(Happening { id, event: Event::ParentIll, date: d.add(k), told: false });
        life::staff_hears(&mut w, i, Event::ParentIll, d.add(k), &on);
    }
    assert!(!w.folk.life.events.iter().any(|h| h.id == id && h.told));
    // He tells you himself when you ask after home: you know it from then.
    life::tell(&mut w, id, Some(Event::ParentIll));
    assert!(life::known_event(&w, id).is_some());
    assert!(w.people[i].notes.iter().any(|n| n.contains("seriously ill")));
}

#[test]
fn it_saves_and_an_older_background_loads_without_it() {
    let (mut w, _, men) = elsewhere();
    let (i, d) = (men[3], w.today);
    let id = w.people[i].player.id;
    w.people[i].bg.hear_from_home(HomeNews::ParentIll, d);
    w.folk.life.events.push(Happening { id, event: Event::ParentIll, date: d, told: true });
    let f = std::env::temp_dir().join(format!("afm-life-{}.afm", std::process::id()));
    crate::save::write_world(&w, &f, "test", "", None).unwrap();
    let r = crate::save::read_world(&f).unwrap();
    let _ = std::fs::remove_file(&f);
    let k = crate::world::folk::person(&r, id).unwrap();
    assert_eq!((r.people[k].bg.news, r.people[k].bg.news_on), (HomeNews::ParentIll, d));
    assert_eq!(life::known_event(&r, id), life::known_event(&w, id));
    let mut old = serde_json::to_value(&w.people[i].bg).unwrap();
    old.as_object_mut().unwrap().retain(|k, _| !k.starts_with("news"));
    let bg: crate::world::background::Background = serde_json::from_value(old).unwrap();
    assert_eq!(bg.news, HomeNews::None);
}
