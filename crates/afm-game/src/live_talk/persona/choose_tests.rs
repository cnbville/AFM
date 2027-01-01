//! He chooses what to say and asks you back (talk direction lane TD5,
//! items 9 and 10, `docs/design/talk-direction.md`): his life is his to
//! pick from, only what he said is kept as told, and a question he asks
//! you back is kept as his, so your next line is heard as its answer.

use afm_ai::fake::body;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::talk::store::{self, Back};
use serde_json::{Value, json};

use super::super::{ear::EAR, voice, voice::VOICE};
use super::personal_tests::{could, last_ear, last_voice};
use super::tests::{act, ear, game, say, talk, trust};

/// The voice's reply with what he told (`shared`) and his question back.
fn picked(line: &str, shared: &[usize], back: &str) -> Value {
    body(&json!({ "line": line, "colour": "", "shared": shared, "asked_back": back }).to_string(), 900, 60)
}

/// The text of the card's `n`th thing he could share.
fn nth(list: &str, n: usize) -> String {
    list.lines().find_map(|l| l.strip_prefix(&format!("{n}. "))).unwrap_or_default().to_string()
}

#[test]
fn he_picks_what_he_tells_and_the_rest_stays_his() {
    let (mut g, f, him) = game("choose-picks", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "a check-in");
    f.push(EAR, Ok(ear(vec![act("question", "", "Home", "")], vec![], false)));
    f.push(VOICE, Ok(picked("My mom raised me, Coach. Still back home.", &[2], "none")));
    say(&mut g, id, "Tell me a bit about you.");
    let card = last_voice(&f);
    let list = could(&card);
    eprintln!("choose: his card's life to pick from:\n{list}");
    assert!(list.lines().count() >= 2, "{card}");
    assert!(list.lines().count() <= afm_engine::world::folk::persona::home::SHARE_MAX, "{list}");
    assert!(card.contains("Put the numbers of the ones you tell in shared"), "{card}");
    // The game's own list holds none of it: he isn't told to say it all.
    let decided = card.split("What the game decided you say this turn").nth(1).unwrap_or_default();
    let decided = decided.split("What you could share").next().unwrap_or_default();
    assert!(!decided.contains(&nth(&list, 1)), "{decided}");
    // Only what he told is kept.
    let w = g.world.as_ref().unwrap();
    let kept: Vec<String> = store::shared(w, Them::Player(him)).into_iter().filter(|(y, _)| !*y).map(|x| x.1).collect();
    assert_eq!(kept, vec![nth(&list, 2)], "{list}");
    // What he left out is still his to tell: asked on, it's on his card
    // again, and nobody "already told you".
    let first = nth(&list, 1);
    f.push(EAR, Ok(ear(vec![act("question", "", "Home", "")], vec![], false)));
    f.push(VOICE, Ok(picked("Two little sisters too.", &[], "none")));
    say(&mut g, id, "What else? Who's at home?");
    let card = last_voice(&f);
    assert!(could(&card).contains(&first), "{card}");
    assert!(!card.contains("already told you"), "{card}");
}

#[test]
fn a_reply_that_doesnt_say_what_it_told_keeps_what_hed_tell_at_once() {
    let (mut g, f, him) = game("choose-unsaid", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "a check-in");
    f.push(EAR, Ok(ear(vec![act("question", "", "Home", "")], vec![], false)));
    f.push(VOICE, Ok(body(&json!({ "line": "Good, Coach.", "colour": "" }).to_string(), 900, 60)));
    say(&mut g, id, "Tell me about yourself.");
    let list = could(&last_voice(&f));
    let w = g.world.as_ref().unwrap();
    let kept = store::told_keys(w, Them::Player(him));
    assert!(!kept.is_empty() && kept.len() <= 3 && kept.len() <= list.lines().count(), "{kept:?} of {list}");
}

#[test]
fn his_question_back_is_his_and_your_answer_is_heard_as_one() {
    let (mut g, f, him) = game("choose-back", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "a check-in");
    f.push(EAR, Ok(ear(vec![act("question", "", "Home", "")], vec![], false)));
    f.push(VOICE, Ok(picked("Doing good, Coach. How's your family settling in?", &[1], "coach_family")));
    say(&mut g, id, "How's everybody at home?");
    let w = g.world.as_ref().unwrap();
    let back = store::open(w, id).and_then(|o| o.back()).cloned();
    assert!(back.as_ref().is_some_and(|b| b.about == Back::Family && b.who == Them::Player(him)), "{back:?}");
    assert!(back.is_some_and(|b| b.words.ends_with('?')));
    // Your answer: the ear sees his question, his card hears the answer.
    let mut opens = act("opens", "", "", "");
    opens["words"] = json!("the kids love the new school");
    f.push(EAR, Ok(ear(vec![opens], vec![], false)));
    f.push(VOICE, Ok(picked("That's good to hear.", &[], "none")));
    say(&mut g, id, "Good, the kids love the new school.");
    let ear_card = last_ear(&f);
    assert!(ear_card.contains("asked the coach back, about the coach's family"), "{ear_card}");
    let card = last_voice(&f);
    assert!(card.contains("He answered what you asked him back, about the coach's family"), "{card}");
    // Answered, it is off the table.
    let w = g.world.as_ref().unwrap();
    assert!(store::open(w, id).and_then(|o| o.back()).is_none());
}

#[test]
fn ignoring_his_question_back_costs_a_little() {
    let (mut g, f, him) = game("choose-dodge", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "a check-in");
    f.push(EAR, Ok(ear(vec![act("question", "", "Home", "")], vec![], false)));
    f.push(VOICE, Ok(picked("Fine, Coach. How's the job treating you?", &[], "coach_job")));
    say(&mut g, id, "How's home?");
    let before = trust(&g, him);
    let v = json!({ "acts": [], "hits": [], "dodged": true, "not_talk": false });
    f.push(EAR, Ok(body(&v.to_string(), 1200, 120)));
    f.push(VOICE, Ok(picked("Alright.", &[], "none")));
    say(&mut g, id, "Anyway, film at three.");
    let after = trust(&g, him);
    let w = g.world.as_ref().unwrap();
    let full = afm_engine::world::folk::persona::talk::hits::dodged(w, Them::Player(him)).trust
        * afm_engine::world::folk::talk_worth::yours(w, him);
    assert!(after < before, "{before} -> {after}");
    assert!(before - after <= -full * store::BACK_DODGED + 0.002, "half a dodge: {before} -> {after}, full {full}");
    assert!(last_voice(&f).contains("didn't answer what you asked"), "{}", last_voice(&f));
}

#[test]
fn a_question_back_counts_only_when_his_line_still_asks_it() {
    let reply = json!({ "line": "Good, Coach.", "colour": "", "shared": [1, 3], "asked_back": "coach_life" });
    let (shared, back) = voice::picks(&reply, "Good, Coach.");
    assert_eq!(shared, Some(vec![1, 3]));
    assert!(back.is_none(), "no question left in the line");
    let (_, back) = voice::picks(&reply, "Good, Coach. Where'd you grow up?");
    assert_eq!(back, Some((Back::Life, "Where'd you grow up?".to_string())));
    let (shared, back) = voice::picks(&json!({ "line": "x", "colour": "" }), "x?");
    assert!(shared.is_none() && back.is_none());
    assert!(voice::VOICE_RULES.contains("asked_back") && voice::schema()["required"].to_string().contains("shared"));
}
