//! Big for you (`world::yours`, screen gaps of 2026-12-22, gap 6): the
//! watcher tells your games with your record, a long injury, a man who
//! left, your staff's changes and your job's, nothing on its first look or
//! after a job change; the recap of a stretch you were away for takes what
//! was told in it; and news told to stop the clock brings a holiday back.

use super::assignments::{empty, you};
use crate::calendar::Moment;
use crate::game::stats::GameStats;
use crate::world::World;
use crate::world::seat::{Job, SeatGame};
use crate::world::yours::{self, Group, News, Weight};

fn nfl_career() -> (World, usize) {
    let mut w = empty();
    let t = (0..w.clubs.len())
        .filter(|&t| crate::world::franchise::active_in(&w, t, w.year))
        .max_by_key(|&t| w.clubs[t].roster.len())
        .unwrap();
    w.start_career(&you(), Job::Nfl(t), 7);
    (w, t)
}

fn game(w: &World, t: usize, other: usize, score: [i32; 2]) -> SeatGame {
    let stats = GameStats { score, ..Default::default() };
    SeatGame {
        date: w.today,
        level: crate::calendar::Level::Nfl,
        teams: [t, other],
        names: [w.nfl_team_name(t), w.nfl_team_name(other)],
        stats,
        replay: Vec::new(),
        marks: Vec::new(),
        gone: Vec::new(),
        spread: None,
        neutral: false,
        talks: Default::default(),
        whistle: Some(w.now()),
        mine: Some(0),
        hurt: Vec::new(),
        rested: Vec::new(),
    }
}

fn news(w: &World) -> Vec<News> {
    w.career.as_ref().unwrap().yours.news.clone()
}

#[test]
fn the_watcher_tells_what_changed_on_your_team() {
    let (mut w, t) = nfl_career();
    yours::watch(&mut w);
    assert!(news(&w).is_empty(), "the first look tells nothing: {:?}", news(&w));

    // Two games, a man out six weeks, a man released, a new coordinator.
    let other = (t + 1) % w.clubs.len();
    let g1 = game(&w, t, other, [24, 17]);
    let g2 = game(&w, t, other, [10, 31]);
    w.seat_games.extend([g1, g2]);
    let roster = crate::world::counts::roster(&w, crate::world::folk::Team::Nfl(t));
    let (hurt, cut) = (roster[0], roster[1]);
    w.people[hurt].pro.as_mut().unwrap().out_weeks = 6;
    let cut_id = w.people[cut].player.id;
    w.clubs[t].roster.retain(|&k| k != cut);
    w.people[cut].pro.as_mut().unwrap().team = None;
    let me = w.career.as_ref().unwrap().coach;
    let new_oc = (0..w.coaches.len()).find(|&k| k != me && Some(k) != w.nfl[t].oc).unwrap();
    w.nfl[t].oc = Some(new_oc);
    yours::watch(&mut w);

    let told = news(&w);
    let of = |g: Group| told.iter().filter(|n| n.group == g).collect::<Vec<_>>();
    let games = of(Group::Results);
    assert_eq!(games.len(), 2, "{told:?}");
    assert!(games[0].text.contains("Beat") && games[0].note.starts_with("1-0"), "{:?}", games[0]);
    assert!(games[1].text.contains("Lost to") && games[1].note.starts_with("1-1"), "{:?}", games[1]);
    let hurt_id = w.people[hurt].player.id;
    assert!(of(Group::Hurt).iter().any(|n| n.about == Some((0, hurt_id)) && n.text.contains("6 weeks")), "{told:?}");
    let left = of(Group::Lost);
    assert!(left.iter().any(|n| n.about == Some((0, cut_id)) && n.note == "A free agent."), "{told:?}");
    assert!(
        of(Group::Staff)
            .iter()
            .any(|n| n.text.contains("offensive coordinator") && n.about == Some((1, new_oc as u32))),
        "{told:?}"
    );
    assert!(told.iter().all(|n| n.weight == Weight::Recap), "the watcher only fills the recap");

    // A second look with nothing new tells nothing new.
    yours::watch(&mut w);
    assert_eq!(news(&w).len(), told.len());
}

#[test]
fn a_new_job_starts_a_fresh_look() {
    let (mut w, t) = nfl_career();
    yours::watch(&mut w);
    let other = (0..w.clubs.len()).find(|&o| o != t && crate::world::franchise::active_in(&w, o, w.year)).unwrap();
    w.seat.as_mut().unwrap().nfl_team = Some(other);
    yours::watch(&mut w);
    assert!(news(&w).is_empty(), "a whole new roster is no news: {:?}", news(&w));
}

#[test]
fn the_recap_takes_the_news_of_the_stretch_you_were_away() {
    let (mut w, _) = nfl_career();
    let start = w.now();
    let n = |key: &str, at: Moment| News { at, ..News::new(&w, key, Group::Results, key) };
    let list = vec![n("before", start), n("inside", start.add_minutes(600)), n("later", start.add_minutes(2000))];
    let c = w.career.as_mut().unwrap();
    // You stood here, and Continue would have stopped an hour on.
    c.desk.stand(start, start.add_minutes(60), start, &[]);
    // Back three days on: the clock ran past the stop it would have made.
    let back = start.add_minutes(1000);
    c.desk.stand(back, back.add_minutes(60), back, &list);
    let recap = c.desk.recap.as_ref().expect("a recap");
    assert_eq!(recap.news.iter().map(|n| n.key.as_str()).collect::<Vec<_>>(), ["inside"]);
    // A stop Continue would have made adds nothing.
    let next = back.add_minutes(60);
    c.desk.stand(next, next.add_minutes(60), next, &list);
    assert_eq!(c.desk.recap.as_ref().unwrap().news.len(), 1);
}

#[test]
fn news_told_to_stop_brings_a_holiday_back() {
    let (mut w, _) = nfl_career();
    let start = w.today;
    let mut told = false;
    let back = crate::world::clock::holiday_to_with(&mut w, start.add(10), &mut |w| {
        if !told && w.today >= start.add(3) {
            told = true;
            let n = News::new(w, "job:ruling", Group::Job, "The NCAA ruled on your program").weight(Weight::Stop);
            yours::tell(w, n);
        }
    });
    assert_eq!(back.why, vec!["The NCAA ruled on your program".to_string()]);
    assert_eq!(back.day, start.add(3));
}

/// Your own targets: one who picks another school, and a commitment who
/// flips, are told once, stop Next for you and leave a holiday alone. A
/// board man you don't work yourself, and one you pulled, are not.
#[test]
fn a_target_of_yours_who_picks_another_school_stops_next_for_you() {
    use crate::world::Stage;
    use crate::world::front_office::college::{Source, Standing, Target};
    let mut w = super::legacy::seat("scholarship");
    w.add_class_aged(17);
    let mine = w.seat.and_then(|s| s.program).unwrap();
    let other = (0..w.programs.len()).find(|&p| p != mine).unwrap();
    let men: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let c = &w.people[i].cal;
            w.people[i].stage == Stage::HighSchool && c.commit.is_none() && c.signed.is_none()
        })
        .take(4)
        .collect();
    let [open, ours, board, pulled] = men[..] else { panic!("four recruits: {}", men.len()) };
    let day = w.today;
    w.people[ours].cal.commit = Some((mine, day, false));
    w.front_office.college.program = Some(mine);
    w.front_office.college.board.clear();
    for i in men.iter().copied() {
        w.front_office.college.board.push(Target {
            id: w.people[i].player.id,
            added: day,
            by: Source::You,
            offered: Some(day),
            pulled: None,
            priority: i != board && i != ours,
            nil: None,
            nil_coll: None,
            years: 0,
            why: None,
            seen: Standing::Open,
        });
    }
    yours::watch(&mut w);
    assert!(news(&w).is_empty(), "the first look tells nothing: {:?}", news(&w));

    let from = w.now().add_minutes(-1);
    for i in men.iter().copied() {
        w.people[i].cal.commit = Some((other, day, false));
    }
    let id = w.people[pulled].player.id;
    w.front_office.college.board.iter_mut().filter(|t| t.id == id).for_each(|t| t.pulled = Some(day));
    yours::watch(&mut w);
    let told: Vec<News> = news(&w).into_iter().filter(|n| n.group == Group::Missed).collect();
    let about = |i: usize| told.iter().find(|n| n.about == Some((0, w.people[i].player.id)));
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(about(open).is_some_and(|n| n.text.contains(" chose ") && n.gear), "{told:?}");
    assert!(about(ours).is_some_and(|n| n.text.contains(" flipped from you to ")), "{told:?}");
    assert_eq!(yours::gear_stops(&w, from, w.now()).len(), 2);
    assert!(yours::stops(&w, from, w.now()).is_empty(), "a holiday plays on");
    yours::watch(&mut w);
    assert_eq!(news(&w).iter().filter(|n| n.group == Group::Missed).count(), 2, "told once");
}
