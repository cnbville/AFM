//! The mind's call on the fake (lane MT0, `docs/design/talk-understanding.md`
//! section 18, "with fixed replies"): the conversation's shape and cache,
//! the model and its think, his picture with dates and moves, one more try
//! on a conflict, a decision not done after two, nothing booked on a
//! failure, booked once, and a waiting man thinking again outside a talk.

use std::sync::{Arc, Mutex};

use afm_ai::{Client, Failure, Fake, Spend, fake::body, schema_problems};
use afm_engine::calendar::Date;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::mind::{Event, Frame, Minds, Move, PLAYER_MOVES, Source, Window};
use serde_json::{Value, json};

use super::*;

const HIM: Them = Them::Player(7);

fn frame(today: Date, coach: &[&str]) -> Frame {
    Frame {
        with: HIM,
        today,
        moves: PLAYER_MOVES.to_vec(),
        events: vec![
            Event { key: "pruitt".into(), what: "your sit-down with Coach Pruitt".into(), day: Date::ymd(2027, 1, 8) },
            Event { key: "spring".into(), what: "spring practice starts".into(), day: Date::ymd(2027, 3, 3) },
        ],
        window: Some(Window {
            key: "portal-2027-winter".into(),
            what: "The winter portal window".into(),
            opens: Date::ymd(2027, 1, 2),
            closes: Date::ymd(2027, 1, 16),
        }),
        names: vec!["Coach Pruitt".into()],
        coach_lines: coach.iter().map(|s| s.to_string()).collect(),
        means: None,
        pay: None,
        own_work: false,
    }
}

fn picture() -> Picture {
    Picture {
        who: "Marcus Hill, 20, a redshirt sophomore cornerback from Valdosta, Georgia.".into(),
        situation: "Third at corner on the chart he has seen. Two other schools have called.".into(),
        knows: String::new(),
        life: "His mother is a nurse.".into(),
        between: "You have met the coach twice.".into(),
        rules: "You can enter the portal only while its window is open.".into(),
        money: String::new(),
    }
}

fn client() -> (Client, Arc<Fake>) {
    let fake = Arc::new(Fake::new());
    (Client::new(fake.clone(), Arc::new(Mutex::new(Spend::memory()))), fake)
}

fn record(line: &str, decision: Value, word: Value) -> Value {
    json!({
        "line": line,
        "note": "He answered what I asked.",
        "decision": decision,
        "coach_word": word,
        "my_word": null,
        "claims": [],
        "standing": {"trust": "higher", "trust_by": "a little", "mood": "same", "mood_by": "none"},
        "motive": null,
        "came_across": {"heat": "calm", "language": "clean", "aimed_at": "the work", "care": "some", "style": "asked"}
    })
}

fn wait(event: &str, passes: bool) -> Value {
    json!({"move": "wait", "terms": "", "reason": "I haven't met the man who'd coach me.",
           "wait": {"to_see": "how the sit-down goes", "event": event, "last_day": null, "passes_window": passes}})
}

fn push(f: &Fake, v: &Value) {
    f.push(MIND, Ok(body(&v.to_string(), 120, 300)));
}

const LINE: &str = "You'll get first-group reps in camp, every day of it. Are you with us?";

#[test]
fn the_record_form_is_one_the_api_takes() {
    assert_eq!(schema_problems(&schema()), Vec::<String>::new());
}

#[test]
fn the_talk_is_a_real_conversation_with_his_picture_cached() {
    let f = frame(Date::ymd(2027, 1, 3), &["Sit down, Marcus.", LINE]);
    let pic = picture().text(&f);
    let talk = vec![Exchange {
        notes: vec![],
        coach: "Sit down, Marcus.".into(),
        his: record("Yes sir.", Value::Null, Value::Null),
    }];
    let notes = vec!["Coach Pruitt was hired on Saturday 2 January 2027.".to_string()];
    let req = request(&pic, &talk, &notes, LINE, HAIKU);
    let rules = format!("{MIND_RULES}\n\n{WORK_WORD_RULE}\n\n{LESS_PAY_RULE}");
    assert_eq!((req.label.as_str(), req.rules.as_str(), req.cache_rules), (MIND, rules.as_str(), true));
    assert_eq!(req.history.len(), 3);
    assert!(
        req.history[0].cache && req.history[0].role == "user" && req.history[0].text == pic,
        "his picture first, cached"
    );
    assert_eq!(req.history[1].text, "Coach: Sit down, Marcus.");
    assert_eq!(req.history[2].role, "assistant");
    assert!(
        req.user.starts_with("[From the game] Coach Pruitt was hired") && req.user.ends_with(&format!("Coach: {LINE}"))
    );
    assert_eq!(req.cuts.len(), 1, "the newest turn ends a cached block");
    assert_eq!((req.think.as_deref(), req.max_tokens), (Some("medium"), MIND_TOKENS));
    // Thinking stays on at Sonnet's own effort.
    assert_eq!(request(&pic, &talk, &notes, LINE, SONNET).think.as_deref(), Some("high"));
    // The rules carry no example: they stay the same for everyone.
    assert!(!MIND_RULES.contains("e.g.") && !MIND_RULES.contains("For example"));
}

#[test]
fn a_talk_with_a_deadline_plays_on_sonnet() {
    let mut f = frame(Date::ymd(2027, 1, 3), &[]);
    assert_eq!(model_for(&f, HAIKU), SONNET);
    f.window = None;
    f.events.clear();
    assert_eq!(model_for(&f, HAIKU), HAIKU);
}

#[test]
fn his_picture_gives_dates_not_durations_and_what_he_can_decide() {
    let f = frame(Date::ymd(2027, 1, 3), &[]);
    let t = picture().text(&f);
    assert!(t.contains("Today is Sunday 3 January 2027."), "{t}");
    assert!(t.contains("The winter portal window opens Saturday 2 January 2027 and closes Saturday 16 January 2027."));
    assert!(t.contains("[spring] spring practice starts: Wednesday 3 March 2027."));
    for m in PLAYER_MOVES {
        assert!(t.contains(&format!("{}: {}", m.key(), m.words())));
    }
    assert!(!t.contains("Your money"), "an empty part is left out");
}

#[test]
fn a_clean_line_is_one_call_and_books_once() {
    let (c, fake) = client();
    let f = frame(Date::ymd(2027, 1, 3), &[LINE]);
    let quote = json!({"quote": "You'll get first-group reps in camp, every day of it.", "terms": "first-group reps every day of camp"});
    push(
        &fake,
        &record(
            "Then I'm in, Coach.",
            json!({"move": "stay", "terms": "", "reason": "real reps", "wait": null}),
            quote,
        ),
    );
    let Outcome::Ready(r) = turn(&c, &f, &picture(), &[], &[], LINE, HAIKU) else { panic!() };
    assert_eq!((r.calls, r.repaired, r.not_done.is_none()), (1, false, true));
    assert!(r.nano > 0);
    let mut m = Minds::default();
    let t = m.ticket();
    let src = Source::Talk { scene: 4, line: 0 };
    assert_eq!(r.book(&mut m, &f, src, t), 0);
    assert_eq!(r.book(&mut m, &f, src, t), 0, "a second confirm books nothing new");
    assert_eq!((m.turns.len(), m.decisions.len(), m.words.len()), (1, 1, 1));
    assert_eq!(m.current(HIM, Some("portal-2027-winter")).unwrap().mv, Move::Stay);
}

#[test]
fn a_wait_past_the_window_is_told_and_answered_once_more() {
    let (c, fake) = client();
    let f = frame(Date::ymd(2027, 1, 3), &[LINE]);
    push(&fake, &record("Let me see how spring goes.", wait("spring", false), Value::Null));
    push(&fake, &record("Then I'll know after I sit down with Coach Pruitt.", wait("pruitt", false), Value::Null));
    let Outcome::Ready(r) = turn(&c, &f, &picture(), &[], &[], LINE, SONNET) else { panic!() };
    assert_eq!((r.calls, r.repaired, r.not_done.as_deref()), (2, true, None));
    let again = &fake.asked()[1];
    assert_eq!(again.history.last().unwrap().role, "assistant", "he sees his own first answer");
    assert!(
        again.user.contains("closes on Saturday 16 January 2027") && again.user.contains("pass on this window"),
        "{}",
        again.user
    );
    let mut m = Minds::default();
    r.book(&mut m, &f, Source::Talk { scene: 4, line: 0 }, 1);
    assert_eq!(m.decisions[0].wait.as_ref().unwrap().wake, Date::ymd(2027, 1, 8));
}

#[test]
fn a_decision_that_fails_twice_is_not_done_and_says_why() {
    let (c, fake) = client();
    let f = frame(Date::ymd(2027, 1, 3), &[LINE]);
    push(&fake, &record("Let me see how spring goes.", wait("spring", false), Value::Null));
    push(&fake, &record("I still want to see spring.", wait("spring", false), Value::Null));
    let Outcome::Ready(r) = turn(&c, &f, &picture(), &[], &[], LINE, SONNET) else { panic!() };
    assert!(r.checked.rec.decision.is_none());
    assert!(r.not_done.as_deref().unwrap().contains("16 January 2027"));
    assert_eq!(r.checked.rec.line, "I still want to see spring.", "his line still shows");
    let mut m = Minds::default();
    r.book(&mut m, &f, Source::Talk { scene: 4, line: 0 }, 1);
    assert!(m.decisions.is_empty());
}

#[test]
fn a_made_up_name_or_number_gets_one_more_try_then_books_nothing() {
    let (c, fake) = client();
    let f = frame(Date::ymd(2027, 1, 3), &[LINE]);
    push(&fake, &record("Coach Hollis back home said 40 snaps.", Value::Null, Value::Null));
    push(&fake, &record("Coach Hollis back home said to trust you.", Value::Null, Value::Null));
    assert!(matches!(turn(&c, &f, &picture(), &[], &[], LINE, HAIKU), Outcome::Failed(_)));
    let again = &fake.asked()[1];
    assert!(again.user.contains("Hollis") && again.user.contains("40"), "{}", again.user);
    // Fixed on the second try: it shows.
    push(&fake, &record("Coach Hollis said 40.", Value::Null, Value::Null));
    push(&fake, &record("My coach back home said to trust you.", Value::Null, Value::Null));
    assert!(matches!(turn(&c, &f, &picture(), &[], &[], LINE, HAIKU), Outcome::Ready(_)));
}

#[test]
fn a_failed_call_books_nothing_and_the_line_can_be_said_again() {
    let (c, fake) = client();
    let f = frame(Date::ymd(2027, 1, 3), &[LINE]);
    fake.push(MIND, Err(Failure::Timeout));
    assert_eq!(turn(&c, &f, &picture(), &[], &[], LINE, HAIKU), Outcome::Failed("timeout".into()));
    fake.push(
        MIND,
        Ok(json!({"content": [], "stop_reason": "refusal", "usage": {"input_tokens": 10, "output_tokens": 0}})),
    );
    assert!(matches!(turn(&c, &f, &picture(), &[], &[], LINE, HAIKU), Outcome::Failed(_)));
    push(&fake, &record("Alright.", Value::Null, Value::Null));
    assert!(matches!(turn(&c, &f, &picture(), &[], &[], LINE, HAIKU), Outcome::Ready(_)));
}

#[test]
fn a_quote_the_coach_never_said_is_no_promise() {
    let (c, fake) = client();
    let f = frame(Date::ymd(2027, 1, 3), &[LINE]);
    push(
        &fake,
        &record("So I'm starting.", Value::Null, json!({"quote": "You're my starter at nickel", "terms": "starts"})),
    );
    let Outcome::Ready(r) = turn(&c, &f, &picture(), &[], &[], LINE, HAIKU) else { panic!() };
    assert!(r.checked.no_quote && r.checked.rec.coach_word.is_none());
}

#[test]
fn a_man_who_waited_thinks_again_on_the_day_and_his_wait_is_replaced() {
    let (c, fake) = client();
    let f = frame(Date::ymd(2027, 1, 3), &[LINE]);
    let mut m = Minds::default();
    push(&fake, &record("Let me sit down with Coach Pruitt first.", wait("pruitt", false), Value::Null));
    let Outcome::Ready(r) = turn(&c, &f, &picture(), &[], &[], LINE, SONNET) else { panic!() };
    let t = m.ticket();
    r.book(&mut m, &f, Source::Talk { scene: 4, line: 0 }, t);
    let day = Date::ymd(2027, 1, 8);
    let due = m.due(day);
    assert_eq!(due.len(), 1);
    let woke = frame(day, &[]);
    let came = woken(&m, &woke, due[0].decision, &["Coach Pruitt watched all of your tape with you.".into()]);
    assert!(came[0].contains("waiting to see how the sit-down goes") && came[0].contains("because I haven't met"));
    assert!(came.last().unwrap().contains("Friday 8 January 2027"));
    push(
        &fake,
        &record("", json!({"move": "stay", "terms": "", "reason": "Pruitt knows my game", "wait": null}), Value::Null),
    );
    let Outcome::Ready(r) = wake(&c, &woke, &picture(), &came, SONNET) else { panic!() };
    let asked = fake.asked().pop().unwrap();
    assert!(
        asked.history[0].cache
            && asked.user.starts_with("[From the game] On Sunday 3 January 2027 you decided to wait")
    );
    let t = m.ticket();
    r.book(&mut m, &woke, Source::Wake { day, decision: due[0].decision }, t);
    m.woke(due[0].decision);
    assert_eq!(m.current(HIM, Some("portal-2027-winter")).unwrap().mv, Move::Stay);
    assert!(m.due(Date::ymd(2027, 1, 20)).is_empty());
}

/// What he'd play for is his to name once you talk money with him; a number
/// on anything else, or before you do, is still one he doesn't know.
#[test]
fn a_figure_on_his_own_pay_is_his_to_name() {
    let ask = "Would you play for less money so we can get a tackle?";
    let f = |pay, line: &str| Frame { pay, ..frame(Date::ymd(2027, 1, 3), &[line]) };
    for line in ["I could do 350, sir.", "Three hundred fifty thousand. That's fifty less.", "$350,000, and I start."] {
        assert!(shown(&f(Some(400_000.0), ask), line, String::new()).is_ok(), "{line}");
        assert!(shown(&f(None, ask), line, String::new()).is_err(), "nothing to cut: {line}");
        assert!(shown(&f(Some(400_000.0), "Sit down."), line, String::new()).is_err(), "no money talk: {line}");
    }
    assert!(shown(&f(Some(400_000.0), ask), "Pay me 600 thousand.", String::new()).is_err(), "more than he makes");
}
