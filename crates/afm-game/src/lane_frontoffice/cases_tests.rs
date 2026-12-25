//! A case that is open when you take the job, on the game's screens (screen
//! gap 4 of 22 December 2026): the career's job file and an offer say what
//! is open, an opening only what is public; the letters on your first day
//! and on the ruling carry it; and what your boss expects leaves out a
//! postseason the ruling closed.

use afm_engine::calendar::Date;
use afm_engine::calendar::infractions::{Body, Grade, RuleId};
use afm_engine::world::coach::{Employer, Role};
use afm_engine::world::data::Division;
use afm_engine::world::front_office::market::{self, Offer};
use afm_engine::world::infractions::case::{Stage, Steps};
use afm_engine::world::infractions::{self as inf, Act, Case, Channel, Forum, Org, Party, Penalty};
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{World, WorldOptions};
use serde_json::{Value, json};

fn you() -> You {
    serde_json::from_value(json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": vec![12.0; afm_engine::world::coach::GROUP_COUNT], "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
    }))
    .unwrap()
}

fn at(stage: Stage, next: Date) -> Steps {
    serde_json::from_value(json!({ "stage": stage, "next": next })).unwrap()
}

/// Two FBS programs of a tiny world, the second with its notice of
/// allegations in and a ruling that closed its postseason last year.
fn charged() -> (World, usize, usize) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let fbs: Vec<usize> = (0..w.programs.len())
        .filter(|&j| w.programs[j].division == Division::FBS && w.programs[j].head_coach.is_some())
        .collect();
    let (a, b) = (fbs[1], fbs[2]);
    let coach = w.programs[b].oc.or(w.programs[b].dc).unwrap();
    let act = Act::new(&w, RuleId::RecruitInducement, Org::Program(b), Party::Coach(coach));
    let k = inf::act(&mut w, act);
    let mut c = Case::new(&w, Forum::Rules(Body::Ncaa), Org::Program(b), Channel::Knower);
    c.opened = Some(w.today.add(-200));
    let mut s = at(Stage::Allegations, w.today.add(30));
    s.notice = Some(w.today.add(-10));
    c.steps = Some(Box::new(s));
    let id = inf::open(&mut w, c, &[k]);
    w.infractions.open.push(id);
    let until = w.dates.season;
    let mut r = Case::new(&w, Forum::Rules(Body::Ncaa), Org::Program(b), Channel::Paper);
    let day = w.today.add(-300);
    (r.opened, r.decided, r.ruled) = (Some(day.add(-300)), Some(day), true);
    r.penalties = vec![Penalty::Postseason { years: 2, until }];
    let mut s = at(Stage::Decided, day);
    s.grade = Some(Grade::LevelI);
    r.steps = Some(Box::new(s));
    inf::open(&mut w, r, &[]);
    w.programs[b].era.ban_until = until;
    (w, a, b)
}

fn lines(v: &Value) -> String {
    v["cases"].as_array().expect("its cases").iter().map(|x| x.as_str().unwrap()).collect::<Vec<_>>().join(" ")
}

#[test]
fn the_job_says_so_before_you_sign_and_your_mail_after() {
    let (mut w, a, b) = charged();
    let season = w.dates.season;
    let ban = format!("No postseason through the {season} season.");
    // The career's job file (a program with a team to dress is listed).
    let kept = w.programs[b].roster.clone();
    w.programs[b].roster = (0..30).collect();
    let jobs = crate::setup::jobs(&w, "college");
    let all: Vec<&Value> = jobs.as_array().or(jobs["jobs"].as_array()).expect("the jobs").iter().collect();
    let told: Vec<&&Value> = all.iter().filter(|j| !j["cases"].as_array().unwrap().is_empty()).collect();
    assert_eq!(told.len(), 1, "only the charged program");
    let text = lines(told[0]);
    assert!(text.contains("notice of allegations") && text.contains(&ban), "{text}");
    let asks = told[0]["expectation"].as_str().unwrap();
    assert!(asks.contains("closed the postseason to us through"), "{asks}");
    w.programs[b].roster = kept;

    // An offer in mid-career.
    w.start_career(&you(), Job::College(a), 7);
    let today = w.today;
    w.career.as_mut().unwrap().market.offers.push(Offer {
        table: None,
        employer: Employer::College(b),
        role: Role::HeadCoach,
        prestige: 0.5,
        made: today,
        until: today.add(5),
        pay: 1_000_000.0,
        years: 4,
        why: "They want you.".into(),
        family: "They'd move with you.".into(),
    });
    let v = super::setup::market_view(&w);
    let text = lines(&v["offers"][0]);
    assert!(text.contains("notice of allegations") && text.contains(&ban), "{text}");
    assert!(v["openings"].as_array().unwrap().iter().all(|o| o["cases"].is_array()));
    // What needs you: its last day is yours to the end, so it has no hour.
    let needs = crate::lane_core::needs::rows(&w);
    let offer = needs.iter().find(|r| r["kind"] == "A job offer").expect("an offer needs an answer");
    let last = crate::views::date_text(today.add(5));
    assert_eq!((&offer["by"], &offer["at"], &offer["in"]), (&json!(last), &Value::Null, &json!(5)));

    let (_, said) = crate::big::consequence(&w, "market_accept", &json!({ "k": 0 })).expect("it asks first");
    assert!(said.what.contains("notice of allegations") || said.cost.contains("notice of allegations"));

    // You take it: the letter of what you walked into is in the inbox once,
    // on your compliance office's memo.
    let gone = w.programs[b].head_coach.take().unwrap();
    w.coaches[gone].job = None;
    market::accept(&mut w, 0).expect("the job is yours");
    crate::lane_core::mail::after_days(&mut w);
    crate::lane_core::mail::after_days(&mut w);
    let mails: Vec<&afm_engine::world::desk::Mail> =
        w.career.as_ref().unwrap().desk.mails.iter().filter(|m| m.subject == "What you walked into").collect();
    assert_eq!(mails.len(), 1);
    let body = mails[0].body.join(" ");
    assert!(mails[0].body[0].ends_with(','), "a greeting first: {body}");
    assert!(body.contains("notice of allegations") && body.contains(&ban), "{body}");
}
