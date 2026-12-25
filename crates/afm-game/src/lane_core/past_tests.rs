//! The mail of a job you left keeps to its own list (final college pass,
//! high 13), and a place that isn't yours writes on its own letterhead
//! (high 14).

use crate::lane_core::{desk, mail};
use afm_engine::world::data::Division;
use afm_engine::world::folk::Team;
use afm_engine::world::seat::{Job, You};
use afm_engine::world::staff::roads;
use afm_engine::world::yours::{self, From, Group, Letter, News, Weight};
use afm_engine::world::{World, WorldOptions, coach};
use serde_json::{Value, json};

fn you() -> You {
    let teaching = vec![12.0; coach::GROUP_COUNT];
    serde_json::from_value(json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
    }))
    .unwrap()
}

/// Another school's answer about a job, from the people who hire or from its
/// head coach.
fn answer(w: &mut World, q: usize, from: From, subject: &str) {
    let letter = Letter { from, subject: subject.into(), body: vec!["We have hired someone else.".into()] };
    let mut n = News::new(w, format!("job:answer:{subject}"), Group::Job, "They hired someone else")
        .weight(Weight::Letter)
        .letter(letter);
    n.team = Some(Team::College(q));
    yours::tell(w, n);
}

fn subjects(w: &World, args: Value) -> Vec<String> {
    desk::list(w, &args)["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|r| r["subject"].as_str().map(String::from))
        .collect()
}

#[test]
fn the_last_jobs_mail_has_its_own_list_and_other_schools_write_on_theirs() {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let fbs: Vec<usize> = (0..w.programs.len()).filter(|&p| w.programs[p].division == Division::FBS).collect();
    let (p, q) = (fbs[0], fbs[1]);
    w.start_career(&you(), Job::College(p), 7);
    let (school, theirs) = (w.program_name(p).to_string(), w.program_name(q).to_string());
    let hc = w.programs[q].head_coach.map(|h| w.coaches[h].name.clone()).expect("a head coach");
    // While you have a job the answer still comes from the school that wrote.
    answer(&mut w, q, From::Head, "While at work");
    mail::after_days(&mut w);
    let find = |w: &World, s: &str| {
        w.career.as_ref().unwrap().desk.mails.iter().find(|m| m.subject == s).cloned().unwrap_or_else(|| panic!("{s}"))
    };
    let m = find(&w, "While at work");
    assert!(m.org.contains(&theirs) && !m.org.contains(&school), "{}", m.org);
    assert_eq!((m.from.as_str(), m.role.as_str()), (hc.as_str(), "Head coach"));
    let before = desk::list(&w, &json!({}));
    assert_eq!(before["past"], 0);
    assert!(before["total"].as_u64().unwrap() >= 1);

    roads::resign(&mut w).unwrap();
    answer(&mut w, q, From::Boss, "Out of work");
    mail::after_days(&mut w);
    assert!(find(&w, "Out of work").org.contains(&theirs));
    // The old desk is off the inbox, kept on its own list, and a search
    // still finds it.
    assert!(!subjects(&w, json!({})).contains(&"While at work".to_string()));
    let past = subjects(&w, json!({ "past": true }));
    assert!(past.contains(&"While at work".to_string()) && !past.contains(&"Out of work".to_string()));
    assert_eq!(desk::list(&w, &json!({}))["past"], past.len() as u64);
    assert_eq!(subjects(&w, json!({ "q": "While at work" })), ["While at work"]);
    assert!(subjects(&w, json!({})).contains(&"Out of work".to_string()));
}
