//! What might have kept each leaver (sanity check seed 402, hands-on J2):
//! the "Portal: N of ours enter" memo gives every man his line, with what
//! might have kept him as your staff read it the day he decided, and the
//! same line stays on his page.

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
