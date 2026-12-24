//! What might have kept each leaver (sanity check seed 402, hands-on J2):
//! the "Portal: N of ours enter" memo gives every man his line, with what
//! might have kept him as your staff read it the day he decided, and the
//! same line stays on his page.

use afm_engine::calendar::{Date, Event, Kind, Level, Loudness, Weekday};
use afm_engine::player::PlayingTime;
use afm_engine::world::data::Division;
use afm_engine::world::seat::{Job, You};
use afm_engine::world::stay_seen::{Gone, Left};
use afm_engine::world::{PortalEntry, Stage, World, WorldOptions};
use serde_json::json;

fn you() -> You {
    let teaching = vec![12.0; afm_engine::world::coach::GROUP_COUNT];
    serde_json::from_value(json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
    }))
    .unwrap()
}

#[test]
fn every_leaver_in_the_memo_has_his_line_with_what_might_have_kept_him() {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let job = Job::College(w.programs.iter().position(|p| p.division == Division::FBS).unwrap());
    w.start_career(&you(), job, 7);
    let pi = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let day = w.today.add(-1);
    if let Some(c) = w.career.as_mut() {
        c.started = day.add(-2);
    }
    let room: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(5).collect();
    // Two pushed out by different things, a graduate, a man sent on, and a
    // fifth past the old memo's three.
    let leaves = [
        (Gone::Chose, Some(1u8), vec![1u8]),
        (Gone::Chose, Some(0), vec![0, 2]),
        (Gone::LastYear, None, vec![]),
        (Gone::Sent, None, vec![]),
        (Gone::Chose, Some(2), vec![3]),
    ];
    let mut ids = Vec::new();
    for (&i, (gone, word, keep)) in room.iter().zip(leaves) {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(pi);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Backup);
        q.cal.portal =
            Some(PortalEntry { entered: day, decide_by: day.add(9), why: "playing time", held: false, looking: false });
        let id = q.player.id;
        w.programs[pi].roster.push(i);
        w.career.as_mut().unwrap().left.push(Left { id, program: pi, date: day, gone, word, keep });
        ids.push(id);
    }
    // Entries written by hand are on none of the kept lists the inbox reads.
    w.kept = Default::default();
    super::after_days(&mut w);
    let desk = &w.career.as_ref().unwrap().desk;
    let m = desk.mails.iter().find(|m| m.subject == "Portal: 5 of ours enter").expect("the leavers' memo");
    assert_eq!(m.why.len(), 5, "every man has his line, the fourth and fifth too: {:?}", m.why);
    for (k, id) in ids.iter().enumerate() {
        let line = m.why.iter().find(|x| x.contains(&format!("[[p:{id}|"))).expect("his line names him");
        let row = m.table.iter().find(|r| r[0].contains(&format!("[[p:{id}|"))).expect("his row");
        match k {
            0 => assert!(line.contains("What might have kept him: earning his trust."), "{line}"),
            1 => assert!(line.contains("a word on his role next fall, or lifting his mood"), "{line}"),
            2 => assert!(line.contains("Nothing of yours: he wanted his last year somewhere else."), "{line}"),
            3 => assert!(line.contains("Nothing to keep: the program sent him on."), "{line}"),
            _ => assert!(row[4] == "A better deal for next year", "{row:?}"),
        }
        assert_eq!(row.len(), 5, "{row:?}");
        assert!(!row[4].is_empty(), "the memo's table says it too: {row:?}");
    }
    assert_eq!(m.table[0][4], "What might have kept him");
    assert_ne!(m.why[0].split(": ").last(), m.why[1].split(": ").last(), "different pushes, different lines");
    // The same line stays on his page.
    let page = crate::views::player(&w, ids[0]).unwrap();
    let left = page["left"].as_array().unwrap();
    assert_eq!(left.len(), 1, "{page}");
    assert!(left[0].as_str().unwrap().ends_with("What might have kept him: earning his trust."), "{left:?}");
}

/// A college seat with `n` men of yours, and the clock put on a Tuesday in
/// February, outside every transfer window, with the inbox read up to the
/// Sunday nine days before.
fn february(n: usize) -> (World, usize, Vec<usize>, Date) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let job = Job::College(w.programs.iter().position(|p| p.division == Division::FBS).unwrap());
    w.start_career(&you(), job, 7);
    let pi = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let room: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    for &i in &room {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(pi);
        q.class_of = year - 1;
        q.college_seasons = 1;
    }
    let mon = Date::ymd(2037, 2, 16).on_or_after(Weekday::Mon);
    w.today = mon.add(1);
    let c = w.career.as_mut().unwrap();
    c.started = mon.add(-20);
    c.desk.through = Some(mon.add(-8));
    (w, pi, room, mon)
}

fn letters(w: &World, start: &str) -> Vec<afm_engine::world::desk::Mail> {
    w.career.as_ref().unwrap().desk.mails.iter().filter(|m| m.subject.starts_with(start)).cloned().collect()
}

/// The men who talked to you before they entered are Monday's one letter,
/// not a letter to answer each night (played year, M16).
#[test]
fn the_men_who_saw_you_first_are_one_letter_a_week() {
    let (mut w, _, room, mon) = february(6);
    for (k, &i) in room.iter().enumerate() {
        let day = mon.add(-6 + k as i32 / 2);
        let (id, name) = (w.people[i].player.id, w.people[i].name.clone());
        w.people[i].cal.portal = Some(PortalEntry {
            entered: day,
            decide_by: day.add(20),
            why: "playing time",
            held: false,
            looking: false,
        });
        // As the world posts it: the name plain, his link beside it.
        let text = format!("{name} entered the transfer portal.");
        let e = Event::new(day, Level::College, Kind::Slot, Loudness::Small, text).rule("people: portal");
        w.calendar.post(e.person(id, &name));
    }
    w.kept = Default::default();
    super::after_days(&mut w);
    let all = letters(&w, "Portal:");
    assert_eq!(all.len(), 1, "{:?}", all.iter().map(|m| (&m.subject, m.date)).collect::<Vec<_>>());
    let m = &all[0];
    assert_eq!((m.subject.as_str(), m.date, m.count), ("Portal: 6 of ours entered last week", mon, 6));
    assert_eq!(m.table.len(), 7);
    assert!(m.table[1..].iter().all(|r| r.len() == m.table[0].len() && r[5] == "Still looking"), "{:?}", m.table);
    assert!(m.answers.is_empty(), "you had your talk: nothing to answer");
    // Read again the next day, it isn't written again.
    w.today = w.today.add(1);
    super::after_days(&mut w);
    assert_eq!(letters(&w, "Portal:").len(), 1);
}

/// Outside a transfer window the landings are Monday's one letter, your own
/// former man told once in it (played year, L32).
#[test]
fn outside_a_window_the_landings_are_one_letter_a_week() {
    let (mut w, pi, room, mon) = february(5);
    let other = (0..w.programs.len()).find(|&j| j != pi).unwrap();
    for (k, &i) in room.iter().enumerate() {
        w.people[i].college = Some(other);
        if k == 0 {
            w.front_office.college.left.push(w.people[i].player.id);
            continue;
        }
        let text = format!("{} transfers from Riverbend to Harlan Tech.", w.people[i].name);
        w.calendar.post(Event::new(mon.add(-7 + k as i32), Level::College, Kind::Transfer, Loudness::Medium, text));
    }
    w.kept = Default::default();
    super::after_days(&mut w);
    let all = letters(&w, "Portal landings");
    assert_eq!(all.len(), 1, "{:?}", all.iter().map(|m| (&m.subject, m.date)).collect::<Vec<_>>());
    assert_eq!((all[0].subject.as_str(), all[0].date), ("Portal landings last week: 1 of ours and 4 others", mon));
    for _ in 0..3 {
        w.today = w.today.add(1);
        super::after_days(&mut w);
    }
    assert_eq!(letters(&w, "Portal landings").len(), 1, "no letter until next Monday");
}
