//! "Leave it to the position coaches" does the work (sanity check seed 402,
//! hands-on J13): the morale memo's hand-off is a real act, each named
//! man's coach sits down with him, and each is a line in the next morning's
//! report from your staff.

use afm_engine::calendar::Weekday;
use afm_engine::world::data::Division;
use afm_engine::world::folk::talks::Reason;
use afm_engine::world::front_office::Duty;
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{Stage, World, WorldOptions};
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
fn leaving_the_morale_memo_to_the_position_coaches_is_a_real_hand_off() {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let job = Job::College(w.programs.iter().position(|p| p.division == Division::FBS).unwrap());
    w.start_career(&you(), job, 7);
    let pi = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    // Last Monday's memo covers the week before it: three men whose mood
    // fell that week.
    let monday = (1..=7).map(|k| w.today.add(-k)).find(|d| d.weekday() == Weekday::Mon).unwrap();
    if let Some(c) = w.career.as_mut() {
        c.started = monday.add(-1);
    }
    let year = w.year;
    let room: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(3).collect();
    let mut ids = Vec::new();
    for &i in &room {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(pi);
        q.class_of = year - 1;
        q.college_seasons = 1;
        let id = q.player.id;
        w.programs[pi].roster.push(i);
        w.folk.moods.push((id, vec![(monday.add(-1), Reason::Benched as u8, -20)]));
        ids.push(id);
    }
    w.kept = Default::default();
    super::after_days(&mut w);
    let (mid, k, named) = {
        let desk = &w.career.as_ref().unwrap().desk;
        let m = desk.mails.iter().find(|m| m.subject == "Morale: 3 players are down").expect("the morale memo");
        let k = m.answers.iter().position(|a| a.label == "Leave it to the position coaches").unwrap();
        let a = &m.answers[k];
        assert_eq!(a.act, super::act::LEAVE_SIT, "wired to the hand-off, not to nothing");
        assert!(a.does.starts_with("His position coach sits down this week with each of them."), "{}", a.does);
        (m.id, k, m.ids.clone())
    };
    assert_eq!(named.len(), 3);
    super::pick(&mut w, mid, k).unwrap();
    let today = w.today;
    let acts: Vec<_> = w.front_office.report.on(today).filter(|a| a.duty == Duty::Players).collect();
    assert_eq!(acts.len(), 3, "a line each for the morning report: {acts:?}");
    for id in &ids {
        assert!(acts.iter().any(|a| a.who.as_ref().map(|x| x.0) == Some(*id) && a.what.contains("sat down with")));
    }
    // No call of yours is logged: it was your staff's word.
    let c = w.career.as_ref().unwrap();
    assert!(!c.desk.contacts.iter().any(|x| ids.contains(&x.id) && x.date == today), "{:?}", c.desk.contacts);
}
