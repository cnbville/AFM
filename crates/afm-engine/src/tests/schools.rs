//! A day at a college as an NFL head coach (NFL Ground, lane NF3:
//! `world/scouting/schools.rs`). Its looks and words read exactly as the
//! same ones do anywhere else; standing opens doors and never a read; you go
//! in the bye or from January to June; and the man you didn't come for is
//! one no list of yours has.

use super::assignments::{empty, seniors, you};
use crate::attributes::Attr;
use crate::calendar::{Date, Weekday};
use crate::world::coach::Group;
use crate::world::ground::standing::Level;
use crate::world::pro::scout_year;
use crate::world::pro::scouts::{self, LookKind};
use crate::world::scouting::own::{self, TripKind};
use crate::world::scouting::readers::{self, COACH, Staff};
use crate::world::scouting::schools::{self, Act, Door, FILM_MEN, State, Stop};
use crate::world::scouting::{Kind, Scouting, dept, pools, predraft, yours};
use crate::world::seat::Job;
use crate::world::{Stage, World};

fn play(w: &mut World, from: Date, to: Date) {
    let mut d = from;
    while d <= to {
        w.today = d;
        scout_year::day(w, d);
        schools::day(w, d);
        d = d.add(1);
    }
}

/// Your club with the coming class open, on a Wednesday in late May.
fn spring() -> World {
    let mut w = empty();
    seniors(&mut w, 600);
    w.options.scale = 1.0;
    w.start_career(&you(), Job::Nfl(0), 7);
    let y = w.year;
    play(&mut w, Date::ymd(y, 5, 1), Date::ymd(y, 5, 27).on_or_after(Weekday::Wed));
    w
}

/// The same club on the Wednesday of its bye, both seasons' games set.
fn bye() -> World {
    let mut w = spring();
    w.nfl_season = Some(crate::world::nfl_year::new_season(&w));
    let release = w.dates.schedule_release;
    crate::world::nfl_year::build_schedule(&mut w, release);
    w.college = Some(crate::world::college::new_season(&w));
    let mut games: Vec<Date> = w.nfl_fixtures(Some(0)).iter().filter_map(|g| g.when).collect();
    games.sort_unstable();
    let gap = games.windows(2).find(|g| g[0].days_to(g[1]) >= 12).expect("a bye");
    let day = gap[0].add(1).on_or_after(Weekday::Wed);
    // The clubs' routes are set on August 1 and their calls made on their
    // days up to it.
    let (from, to) = (w.today.add(1), day);
    play(&mut w, from, to);
    w
}

/// A school with a man on your lists that keeps its practice open, and
/// practices that week.
fn school(w: &World) -> usize {
    schools::targets(w, 0)
        .into_iter()
        .filter(|(c, men)| men.len() >= 2 && schools::door(w, *c) != Door::Closed)
        .map(|x| x.0)
        .find(|&c| {
            schools::opens(w, c, Stop::Practice, w.today, Level::Stranger).is_ok() || !matches!(w.today.month(), 8..=12)
        })
        .unwrap()
}

/// Nobody there knows your club: a stranger.
fn unknown(w: &mut World, c: usize) {
    let tm = &w.nfl[0];
    let yours: Vec<usize> = [tm.head_coach, tm.oc, tm.dc].into_iter().flatten().collect();
    let pr = &w.programs[c];
    let mut theirs: Vec<usize> = pr.position_coaches.iter().copied().flatten().collect();
    theirs.extend([pr.head_coach, pr.oc, pr.dc].into_iter().flatten());
    for k in yours.into_iter().chain(theirs) {
        w.coaches[k].history.clear();
        w.coaches[k].mentor = None;
    }
    w.folk.network.contacts.clear();
    w.clubs[0].scouts.iter_mut().for_each(|s| s.contacts = 0.0);
}

fn ids(w: &World, c: usize) -> Vec<u32> {
    schools::targets(w, 0)[&c].iter().map(|&i| w.people[i].player.id).collect()
}

/// Everything the file and your own eye say of a man.
fn reads(w: &World, id: u32) -> String {
    let (_, _, f) = readers::read(w, Staff::Club(0), id).expect("a file");
    let mine = yours::own_read(w, Staff::Club(0), id, Some(&f));
    format!("{f:?} {:?} {:?}", mine.as_ref().map(|m| m.now), mine.as_ref().map(|m| &m.attrs))
}

#[test]
fn a_days_looks_and_words_read_as_the_same_ones_do_anywhere() {
    let mut a = bye();
    let c = school(&a);
    unknown(&mut a, c);
    let mut b = bye();
    unknown(&mut b, c);
    let men = ids(&a, c);
    let g = Group::of(a.people[a.person_at(men[0]).unwrap()].player.position);
    let d = a.today;
    assert_eq!(schools::standing(&a, 0, c).level, Level::Stranger);
    schools::plan(&mut a, c, d, &[Stop::Practice, Stop::Coach(g)]).unwrap();
    let practice = schools::stop(&mut a, Stop::Practice).unwrap();
    assert_eq!(practice.notes.iter().filter(|n| n.id.is_some()).count(), men.len(), "one day covers them all");
    schools::stop(&mut a, Stop::Coach(g)).unwrap();

    // The same men by the ways the game had: a practice look filed for you
    // and its copy, and three calls to the same coach.
    let who = COACH + readers::you(&b).unwrap() as u32;
    for &id in &men {
        dept::add(&mut b, id, who, Kind::Practice, d);
        dept::club_copy(&mut b, 0, id, LookKind::Coach, d);
        let pos = b.people[b.person_at(id).unwrap()].player.position;
        if Group::of(pos) == g {
            for topic in 0..3 {
                own::ask_source(&mut b, id, 4, topic).unwrap();
            }
        }
    }
    for &id in &men {
        assert_eq!(reads(&a, id), reads(&b, id), "man {id}");
    }
    // The film room's look is your film look, for the first nine.
    let film = schools::stop(&mut a, Stop::Film);
    assert!(film.is_err(), "3.5 of six hours are gone and film takes three");
}

#[test]
fn standing_opens_doors_and_never_a_read() {
    let mut w = bye();
    let c = school(&w);
    unknown(&mut w, c);
    let d = w.today;
    let stranger = schools::standing(&w, 0, c);
    assert_eq!(stranger.level, Level::Stranger, "{stranger:?}");
    assert!(schools::opens(&w, c, Stop::Trainer, d, stranger.level).unwrap_err().contains("stranger"));
    let id = ids(&w, c)[0];
    let who = COACH + readers::you(&w).unwrap() as u32;
    dept::add(&mut w, id, who, Kind::Practice, d);
    let read = reads(&w, id);

    // An area scout who has called there as long as the staff has been in
    // the building: his people are its people.
    let year = w.year;
    let hc = w.programs[c].head_coach.unwrap();
    for s in &mut w.clubs[0].scouts {
        s.contacts = 0.95;
        s.since = year - 8;
    }
    let job = w.coaches[hc].job.as_mut().unwrap();
    (job.since, job.first) = (year - 12, year - 11);
    let long = schools::standing(&w, 0, c);
    assert!(long.level >= Level::Trusted, "{long:?}");
    assert!(long.why[0].contains("8 falls"), "{:?}", long.why);
    assert!(schools::opens(&w, c, Stop::Trainer, d, long.level).is_ok());
    // The scouts' contacts read men on their own (SK9): only standing's own
    // reasons are left in the comparison.
    w.clubs[0].scouts.iter_mut().for_each(|s| s.contacts = 0.0);
    let before = schools::standing(&w, 0, c).points;
    schools::plan(&mut w, c, d, &[Stop::Liaison]).unwrap();
    schools::stop(&mut w, Stop::Liaison).unwrap();
    schools::leave(&mut w).unwrap();
    assert!(schools::standing(&w, 0, c).points > before, "your own day there counts");
    assert_eq!(reads(&w, id), read, "and no read moves with it");

    // The staff is fired: most of it goes with them.
    w.clubs[0].scouts.iter_mut().for_each(|s| s.contacts = 0.95);
    let full = schools::standing(&w, 0, c).points;
    // The new man keeps the same door and knows nobody of yours.
    let habit = schools::door(&w, c);
    let free: Vec<usize> = (0..w.coaches.len()).filter(|&k| k != hc && w.coaches[k].job.is_none()).collect();
    let same = |k: &usize| {
        w.programs[c].head_coach = Some(*k);
        schools::door(&w, c) == habit
    };
    let new = free.into_iter().find(same).unwrap();
    w.coaches[new].history.clear();
    w.coaches[new].mentor = None;
    let mut job = w.coaches[hc].job.unwrap();
    (job.since, job.first) = (year - 1, year);
    w.coaches[new].job = Some(job);
    w.programs[c].head_coach = Some(new);
    let after = schools::standing(&w, 0, c).points;
    assert!(after < 0.65 * full, "{full} to {after}");
}

#[test]
fn a_head_coach_goes_in_the_bye_or_from_january_to_june() {
    let sun = |m, d| Date::ymd(2037, m, d).on_or_after(Weekday::Sun);
    let games = [sun(9, 6), sun(9, 13), sun(9, 27), sun(10, 4)];
    let ok: Vec<Date> = (0..40).map(|k| Date::ymd(2037, 9, 1).add(k)).filter(|&d| schools::in_bye(&games, d)).collect();
    assert_eq!((ok[0], ok.len()), (games[1].add(1), 7), "the week after his last game and no other");

    let mut w = bye();
    let c = school(&w);
    let d = w.today;
    let no = |w: &World, d: Date| schools::free_on(w, d).unwrap_err();
    assert!(no(&w, d.add(-1)).contains("gone"));
    assert!(no(&w, d.add(3)).contains("weekday"));
    assert!(no(&w, d.add(14)).contains("bye week"));
    schools::plan(&mut w, c, d, &[Stop::Liaison]).unwrap();
    // A change of mind before you go replaces the day; one you had is had.
    schools::plan(&mut w, c, d.add(1), &[Stop::Liaison]).unwrap();
    assert_eq!(w.scouting.schools.days.len(), 1);
    schools::plan(&mut w, c, d, &[]).unwrap();
    let usual = w.scouting.schools.days[0].plan.clone();
    assert!(usual.starts_with(&[Stop::Film, Stop::Practice]), "{usual:?}");
    schools::stop(&mut w, Stop::Liaison).unwrap();
    schools::leave(&mut w).unwrap();
    assert!(no(&w, d.add(1)).contains("this fall"));

    let mut w = spring();
    let c = school(&w);
    let d = w.today;
    assert!(no(&w, Date::ymd(w.year, 7, 8)).contains("July"));
    assert!(schools::opens(&w, c, Stop::Practice, d, Level::Home).unwrap_err().contains("isn't practicing"));
    assert!(schools::opens(&w, c, Stop::Meeting(Group::QB), d, Level::Home).is_err());
    // Two days that week are fine, as far as the week's hours go.
    schools::plan(&mut w, c, d, &[Stop::Film, Stop::Strength]).unwrap();
    schools::plan(&mut w, c, d.add(1), &[Stop::Film]).unwrap();
    assert_eq!(w.scouting.schools.days.len(), 2);
    let over = [Stop::Film, Stop::Coach(Group::OL), Stop::Coach(Group::DL), Stop::Coach(Group::DB), Stop::Strength];
    assert!(schools::plan(&mut w, c, d, &over).unwrap_err().contains("six hours"));
    assert!(schools::plan(&mut w, c, d, &[Stop::Film, Stop::Film]).unwrap_err().contains("once"));
}

#[test]
fn stops_cost_the_weeks_hours_and_film_covers_nine_men() {
    let mut w = spring();
    let c = school(&w);
    let d = w.today;
    // Twelve men there.
    let more: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::College && w.people[i].college != Some(c))
        .take(12)
        .collect();
    for i in more {
        w.people[i].college = Some(c);
    }
    let men = ids(&w, c);
    assert!(men.len() > FILM_MEN);
    // The one in your pool comes first.
    let last = *men.last().unwrap();
    pools::put(&mut w, None, &[last]).unwrap();
    assert_eq!(ids(&w, c)[0], last);
    let before = crate::world::folk::talks::hours_left(&w);
    schools::plan(&mut w, c, d, &[Stop::Film]).unwrap();
    let made = schools::stop(&mut w, Stop::Film).unwrap();
    let filmed: Vec<u32> = made.notes.iter().filter_map(|n| n.id).collect();
    assert_eq!((filmed.len(), filmed[0]), (FILM_MEN, last));
    assert!(made.notes.last().unwrap().text.contains("ran out of time"));
    assert_eq!(before - crate::world::folk::talks::hours_left(&w), 3.0);
    assert!(schools::stop(&mut w, Stop::Film).unwrap_err().contains("been there"));
    let who = COACH + readers::you(&w).unwrap() as u32;
    let mine = |id: u32| w.scouting.dept.looks.get(&id).is_some_and(|v| v.iter().any(|l| l.who == who));
    assert!(filmed.iter().all(|&id| mine(id)));
    assert_eq!(ids(&w, c).iter().filter(|&&id| mine(id)).count(), FILM_MEN);
    // With the week's hours gone, no door opens.
    crate::world::folk::talks::charge(&mut w, 40.0);
    assert!(schools::stop(&mut w, Stop::Academic).unwrap_err().contains("hours"));
}

/// A senior at a school no list and no file has, with one skill nobody
/// could miss.
fn nobody(w: &mut World, c: usize) -> u32 {
    let class_of = w.year + 1 - 4;
    let p = w.people.iter_mut().find(|p| p.stage == Stage::Pro && Group::of(p.player.position) == Group::DB).unwrap();
    p.stage = Stage::College;
    p.pro = None;
    p.class_of = class_of;
    p.college = Some(c);
    for a in Attr::ALL {
        p.player.attributes.set(a, 85.0);
    }
    p.player.id
}

#[test]
fn a_man_you_didnt_come_for_jumps_out_with_the_reason() {
    let mut w = bye();
    let c = school(&w);
    unknown(&mut w, c);
    let d = w.today;
    let id = nobody(&mut w, c);
    assert!(!ids(&w, c).contains(&id), "no list of yours has him");
    schools::plan(&mut w, c, d, &[Stop::Practice]).unwrap();
    let made = schools::stop(&mut w, Stop::Practice).unwrap();
    assert!(made.notes.iter().all(|n| n.id != Some(id)), "you didn't come for him");
    let l = w.scouting.schools.leads.last().cloned().expect("a lead");
    assert_eq!((l.id, l.by.as_str(), l.done), (id, "", None));
    assert!(l.reason.len() > 8, "{}", l.reason);
    assert!(!w.clubs[0].files.contains_key(&id), "a name is not a file");
    // Opening one files the look you had at him that day.
    schools::answer(&mut w, id, Act::File, None).unwrap();
    assert!(w.clubs[0].files[&id].iter().any(|x| x.date == d && x.kind == LookKind::Coach));
    assert!(ids(&w, c).contains(&id), "now he is one you come for");
    schools::answer(&mut w, id, Act::Pool, None).unwrap();
    assert!(w.scouting.pools.has(id));

    // A coach brings up his own man only to a club he trusts.
    let mut w = bye();
    unknown(&mut w, c);
    let id = nobody(&mut w, c);
    let g = Group::DB;
    let listed = ids(&w, c)[0];
    let i = w.person_at(listed).unwrap();
    w.people[i].player.position = crate::positions::Position::CB;
    schools::plan(&mut w, c, d, &[Stop::Coach(g)]).unwrap();
    schools::stop(&mut w, Stop::Coach(g)).unwrap();
    assert!(w.scouting.schools.leads.is_empty(), "a stranger hears about the man he asked about");
    w.scouting.schools = Default::default();
    let year = w.year;
    w.clubs[0].scouts.iter_mut().for_each(|s| (s.contacts, s.since) = (0.95, year - 6));
    let hc = w.programs[c].head_coach.unwrap();
    let job = w.coaches[hc].job.as_mut().unwrap();
    (job.since, job.first) = (year - 12, year - 11);
    schools::plan(&mut w, c, d, &[Stop::Coach(g)]).unwrap();
    schools::stop(&mut w, Stop::Coach(g)).unwrap();
    let l = w.scouting.schools.leads.last().cloned().expect("a lead");
    let coach = w.programs[c].position_coaches[g as usize].unwrap();
    assert_eq!((l.id, &l.by), (id, &w.coaches[coach].name));
    schools::answer(&mut w, id, Act::File, None).unwrap();
    assert_eq!(w.scouting.own.sources.iter().filter(|s| s.id == id && s.source == 4).count(), 3, "his word");
    schools::answer(&mut w, id, Act::LetGo, None).unwrap();
}

#[test]
fn a_coach_warns_you_off_a_man_only_at_trusted() {
    let run = |trusted: bool| {
        let mut w = bye();
        let c = school(&w);
        unknown(&mut w, c);
        if trusted {
            let year = w.year;
            w.clubs[0].scouts.iter_mut().for_each(|s| (s.contacts, s.since) = (0.95, year - 6));
            let hc = w.programs[c].head_coach.unwrap();
            let job = w.coaches[hc].job.as_mut().unwrap();
            (job.since, job.first) = (year - 12, year - 11);
        }
        let i = w.person_at(ids(&w, c)[0]).unwrap();
        let g = Group::of(w.people[i].player.position);
        let coach = w.programs[c].position_coaches[g as usize].unwrap();
        (w.coaches[coach].ability.relationships, w.coaches[coach].ability.evaluation) = (20.0, 20.0);
        w.people[i].player.personality.work_ethic = 2.0;
        w.people[i].player.personality.coachability = 2.0;
        let id = w.people[i].player.id;
        let d = w.today;
        schools::plan(&mut w, c, d, &[Stop::Coach(g)]).unwrap();
        let made = schools::stop(&mut w, Stop::Coach(g)).unwrap();
        let ask = w.scouting.own.sources.iter().find(|s| s.id == id).cloned().unwrap();
        (made.notes.into_iter().find(|n| n.id == Some(id)).unwrap(), ask)
    };
    let (cold, a) = run(false);
    let (warm, b) = run(true);
    assert!(!cold.warn && warm.warn, "{cold:?} {warm:?}");
    assert!(warm.text.contains("think twice"), "{}", warm.text);
    // The same man with the same eye and the same draw: only the slant went.
    assert_eq!((a.kind, a.eye, a.key, a.warmth), (b.kind, b.eye, b.key, b.warmth));
    assert_ne!(a.shade, b.shade);
}

#[test]
fn a_day_you_leave_alone_runs_as_planned_and_your_scout_asks_the_rest() {
    let mut w = bye();
    let c = school(&w);
    let d = w.today;
    let men = ids(&w, c);
    schools::plan(&mut w, c, d, &[Stop::Practice, Stop::Strength]).unwrap();
    // A save in between carries it.
    let text = serde_json::to_string(&w.scouting).unwrap();
    w.scouting = serde_json::from_str::<Scouting>(&text).unwrap();
    assert_eq!(serde_json::to_string(&w.scouting.schools).unwrap(), {
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        serde_json::to_string(&serde_json::from_value::<schools::Schools>(v["schools"].clone()).unwrap()).unwrap()
    });
    let day = w.scouting.schools.days[0].clone();
    let next = schools::follows(&w, &day);
    play(&mut w, d.add(1), d.add(1));
    let day = w.scouting.schools.days[0].clone();
    assert_eq!((day.state, day.made.len(), day.settled), (State::Over, 2, true));
    assert!(men.iter().all(|id| w.scouting.dept.looks[id].iter().any(|l| l.date == d && l.kind == Kind::Practice)));
    // Whoever the press saw you there for leaked like any trip of yours.
    assert!(day.seen.len() <= 3);
    for id in &day.seen {
        assert!(w.scouting.predraft.leaks.iter().any(|l| l.player == *id && l.team == 0 && l.real));
        assert!(w.scouting.own.trips.iter().any(|t| t.id == *id && t.kind == TripKind::Practice && t.seen));
    }
    let told = w.calendar.events.values().flatten().filter(|e| e.text.starts_with("Your day at")).count();
    assert_eq!(told, 1);
    // His call, if he has one left there, lands on the day you were told.
    if let Some((who, on, false)) = next {
        let from = d.add(2);
        play(&mut w, from, on);
        let (name, when, done) = schools::follows(&w, &day).unwrap();
        assert_eq!((name, when, done), (who, on, true));
    }
}

#[test]
fn the_day_your_scout_calls_is_the_day_you_are_told() {
    let mut w = bye();
    let d = w.today;
    let (c, k, on) = schools::targets(&w, 0)
        .into_keys()
        .find_map(|c| scout_year::next_call(&w, 0, c).filter(|x| x.1 > d).map(|x| (c, x.0, x.1)))
        .expect("a call to come");
    play(&mut w, d.add(1), on);
    let landed = ids(&w, c)
        .iter()
        .filter_map(|id| w.clubs[0].files.get(id))
        .flatten()
        .any(|l| l.who == k && l.kind == LookKind::School && l.date == on);
    assert!(landed, "{} calls at {c} on {on}", w.clubs[0].scouts[k as usize].name);
}

#[test]
fn only_an_nfl_head_coach_goes_and_a_club_that_stayed_away_is_half_believed() {
    let mut w = empty();
    w.start_career(&you(), Job::College(3), 7);
    let d = w.today;
    assert!(schools::plan(&mut w, 0, d, &[]).unwrap_err().contains("NFL head coach"));
    schools::day(&mut w, d);

    let mut w = spring();
    let c = school(&w);
    let id = ids(&w, c)[0];
    let d = w.today;
    for club in &mut w.clubs {
        club.files.clear();
        club.office.gm.skill = 8.0;
    }
    w.scouting.predraft.leaks.push(predraft::Leak { team: 5, player: id, date: d, real: true, yours: false, to: None });
    let slot = |t: usize| Some(t);
    let away = predraft::leak_pull(&w, 3, id, &slot, 3);
    let look = scouts::Look { who: 0, kind: LookKind::Film, date: d };
    w.clubs[5].files.insert(id, vec![look]);
    assert_eq!(predraft::leak_pull(&w, 3, id, &slot, 3), away, "film is no visit");
    w.clubs[5].files.get_mut(&id).unwrap().push(scouts::Look { kind: LookKind::School, ..look });
    assert!((predraft::leak_pull(&w, 3, id, &slot, 3) - 2.0 * away).abs() < 1e-9 && away > 0.0);

    // You leave the club: a day you hadn't had is off, the leads stay yours.
    schools::plan(&mut w, c, d, &[Stop::Liaison]).unwrap();
    schools::left_club(&mut w);
    assert!(w.scouting.schools.days.is_empty());
}
