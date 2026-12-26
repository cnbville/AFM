//! Plans and short answers (talk direction lane TD12, items 15 and 25,
//! agreed by Cain 2026-12-11). What you plan for the team or for his work
//! is what you told him: he expects it, but it is never judged as a promise
//! (TreVaughn's "we'll be blitzing a lot more this year" read as one). A
//! few words right after his line are your reply to it: "everyone" to
//! Sarah Robinson's ask on who sits practice was heard as praise of her
//! pride.

use afm_engine::world::folk::persona::talk::store;
use serde_json::Value;

use super::super::cards::{self, SHORT_REPLY_WORDS};
use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, ear, game, say, talk, voice};
use crate::Game;
use crate::live_talk::card::Spoken;

fn line(g: &mut Game, f: &afm_ai::Fake, id: u32, reading: Value, said: &str, text: &str) -> Value {
    f.push(EAR, Ok(reading));
    f.push(VOICE, Ok(voice(said, "")));
    let v = say(g, id, text);
    assert_eq!(v["state"], "done", "{v}");
    v
}

fn last(f: &afm_ai::Fake, label: &str) -> String {
    f.asked().into_iter().rev().find(|r| r.label == label).map(|r| r.user).unwrap_or_default()
}

fn settled(g: &Game, id: u32) -> Vec<String> {
    store::open(g.world.as_ref().unwrap(), id).map(|o| o.settled.clone()).unwrap_or_default()
}

fn heard(v: &Value) -> String {
    v["heard"].as_str().unwrap_or_default().to_string()
}

#[test]
fn a_plan_is_what_you_told_him_never_a_promise() {
    let (mut g, f, him) = game("plan-kept", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    let promises = g.world.as_ref().unwrap().folk.promises.len();
    let mut plan = act("plan", "", "", "");
    plan["words"] = "blitz a lot more this year".into();
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![plan], vec![], false),
        "Blitzing's where I do my best work.",
        "We'll be blitzing a lot more this year.",
    );
    let h = heard(&v);
    assert!(h.contains("a plan, not a promise"), "{h}");
    assert!(!h.split("; ").any(|p| p == "a promise"), "{h}");
    assert_eq!(g.world.as_ref().unwrap().folk.promises.len(), promises, "nothing on his promise ledger");
    let s = settled(&g, id);
    assert!(s.iter().any(|x| x.contains("his plan: blitz a lot more this year")), "{s:?}");
    // He keeps it as what you told him: the next line's card says it.
    line(&mut g, &f, id, ear(vec![], vec![], false), "Good.", "Sounds good?");
    let card = last(&f, VOICE);
    assert!(card.contains("his plan: blitz a lot more this year") && card.contains("not a promise"), "{card}");
}

#[test]
fn a_few_words_after_his_ask_are_your_answer() {
    let (mut g, f, him) = game("plan-short", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    line(
        &mut g,
        &f,
        id,
        ear(vec![act("question", "", "Football", "")], vec![], false),
        "What I need from you is a say on who sits practice when the grades are behind.",
        "How are the grades looking?",
    );
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![act("answer", "accept", "", "")], vec![], false),
        "Everybody behind sits, then.",
        "everyone",
    );
    let card = last(&f, EAR);
    assert!(card.contains("read it first as the coach's reply to that line"), "{card}");
    let h = heard(&v);
    assert!(h.contains("your yes to his ask"), "{h}");
    let s = settled(&g, id);
    assert!(s.iter().any(|x| x.starts_with("the coach said yes to")), "{s:?}");
}

#[test]
fn a_short_reply_is_one_right_after_his_line() {
    let his = |t: &str| Spoken { who: "Sarah Robinson".into(), text: t.into() };
    let coach = |t: &str| Spoken { who: "Coach".into(), text: t.into() };
    let scene = Spoken { who: "Scene".into(), text: "She sits down.".into() };
    let asked = vec![coach("How did it get so bad?"), his("I need a say on practice.")];
    assert!(cards::short_reply(&asked, "\"everyone\""));
    assert!(cards::short_reply(&[his("Who sits?"), scene.clone()], "Everyone who's behind."));
    // Past the size it's a line of its own.
    let long = "Everyone who is behind sits practice";
    assert!(long.split_whitespace().count() > SHORT_REPLY_WORDS);
    assert!(!cards::short_reply(&asked, long));
    // Nothing of his to reply to.
    assert!(!cards::short_reply(&[coach("Sit down.")], "everyone"));
    assert!(!cards::short_reply(&[scene], "everyone"));
    assert!(!cards::short_reply(&asked, "..."));
}

#[test]
fn the_ear_knows_a_plan_and_a_short_reply() {
    use super::super::ear::{ACT_MEANINGS, EAR_RULES};
    assert!(ACT_MEANINGS.iter().any(|(k, _)| *k == "plan"));
    assert!(EAR_RULES.contains("SHORT REPLIES") && EAR_RULES.contains("A plan is never a promise"));
    assert!(!EAR_RULES.contains("telling a player what he will get (the job, the ball, a role) commits the coach."));
}

/// A vague role the ear hears beside a plan is the plan's, unless the coach
/// gives his word (Cain 2026-12-20: "we'll be running a west-coast system,
/// so he'll get plenty of responsibility" was heard as "a promise; a plan"
/// and held him to a real role).
#[test]
fn a_role_said_inside_a_plan_is_the_plan() {
    let (mut g, f, him) = game("plan-holds-role", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    let promises = g.world.as_ref().unwrap().folk.promises.len();
    let mut plan = act("plan", "", "", "");
    plan["words"] = "We'll be running a west-coast system".into();
    let mut role = act("promise", "role", "", "");
    role["words"] = "you'll get plenty of responsibility".into();
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![plan.clone(), role.clone()], vec![], false),
        "That suits me.",
        "We'll be running a west-coast system, so you'll get plenty of responsibility.",
    );
    let h = heard(&v);
    assert!(h.contains("a plan"), "{h}");
    assert!(!h.split("; ").any(|p| p.starts_with("a promise")), "{h}");
    assert_eq!(g.world.as_ref().unwrap().folk.promises.len(), promises, "nothing on his promise ledger");
    // Said as his word, the role is a promise beside the plan.
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![plan, role], vec![], false),
        "I'll hold you to that.",
        "We'll be running a west-coast system, and I promise you'll get plenty of responsibility.",
    );
    let h = heard(&v);
    assert!(h.split("; ").any(|p| p.starts_with("a promise")), "{h}");
}

/// A start the ear hears beside a plan, said as how you see him and not as
/// settled, is the plan (the gap "a plan and a promise heard on the same
/// words": Cain's 1 January talk with Anthony Cox, "I saw you as my second
/// running back this year and then a starter next year if you progress
/// well", held him to a start). He keeps the whole ladder as what you told
/// him; said as settled or as your word, the start is a promise.
#[test]
fn a_start_said_as_how_you_see_him_is_the_plan() {
    let (mut g, f, him) = game("plan-holds-start", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    let promises = g.world.as_ref().unwrap().folk.promises.len();
    let mut plan = act("plan", "", "", "");
    plan["words"] = "second running back this year".into();
    let mut start = act("promise", "start", "", "");
    start["when"] = "next_season".into();
    start["value"] = "if you progress well".into();
    start["words"] = "a starter next year".into();
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![plan.clone(), start.clone()], vec![], false),
        "You mean that, Coach?",
        "Well we have to because it's obviously close to the portal and i saw you as my second running back \
         this year and then a starter next year if you progress well.",
    );
    let h = heard(&v);
    assert!(h.contains("a plan"), "{h}");
    assert!(!h.split("; ").any(|p| p.starts_with("a promise")), "{h}");
    assert_eq!(g.world.as_ref().unwrap().folk.promises.len(), promises, "nothing on his promise ledger");
    let s = settled(&g, id);
    assert!(
        s.iter().any(|x| x.contains("second running back this year, then a starter next year")),
        "he keeps the whole ladder: {s:?}"
    );
    // Said as settled, the start is a promise beside the plan.
    let mut settled_start = start.clone();
    settled_start["words"] = "you'll start next year".into();
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![plan.clone(), settled_start], vec![], false),
        "Good.",
        "You're my second back this year, and you'll start next year if you progress well.",
    );
    assert!(heard(&v).split("; ").any(|p| p.starts_with("a promise")), "{}", heard(&v));
}

/// With no plan beside it, a commitment said as intention is still no
/// promise: "I'm heavily considering playing you as a true freshman" is
/// what you mean to do. A settled clause in the same line keeps its own
/// promise (Cain's Emmanuel Wright call: "it'll not be to redshirt").
#[test]
fn intention_is_no_promise_and_a_settled_clause_is() {
    use super::super::ear::intended;
    let wright = "At QB, you'd face SEC talent every single week and i'm heavily considering to play you as a \
                  true freshman. Ofcourse you'd still have to proof yourself but when you go our school, it'll \
                  not be to redshirt.";
    assert!(intended("play you as a true freshman", wright));
    assert!(!intended("it'll not be to redshirt", wright));
    assert!(!intended("no redshirt", wright), "a clause said as settled");
    assert!(!intended("play you as a true freshman, no redshirt", wright), "drawn from a settled sentence too");
    assert!(!intended("", wright), "a promise the game can't find stays the ear's");
    assert!(!intended("you're my starter", "I see you as a leader. You're my starter."));

    let (mut g, f, him) = game("intent-no-plan", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    let promises = g.world.as_ref().unwrap().folk.promises.len();
    let mut early = act("promise", "early_chance", "", "");
    early["words"] = "play you as a true freshman".into();
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![early], vec![], false),
        "I'd like that.",
        "I'm heavily considering playing you as a true freshman.",
    );
    let h = heard(&v);
    assert!(h.contains("a plan") && !h.split("; ").any(|p| p.starts_with("a promise")), "{h}");
    assert_eq!(g.world.as_ref().unwrap().folk.promises.len(), promises);
    assert!(settled(&g, id).iter().any(|x| x.contains("his plan: play you as a true freshman")));
}

/// A plan about something for him is one he counts on (Cain 2026-12-22:
/// "breaking a plan you agreed with a player costs you his trust"): it
/// stays with him past the talk with what it is about, off the promise
/// ledger, on his page and on his mind the next time you talk.
#[test]
fn a_plan_for_him_is_one_he_counts_on_past_the_talk() {
    let (mut g, f, him) = game("plan-counts", true);
    let f = f.unwrap();
    let id = talk(&mut g, him, "role");
    let promises = g.world.as_ref().unwrap().folk.promises.len();
    let mut plan = act("plan", "start", "", "");
    plan["when"] = "next_season".into();
    plan["words"] = "I see you starting for us next year".into();
    let v =
        line(&mut g, &f, id, ear(vec![plan], vec![], false), "Good to hear.", "I see you starting for us next year.");
    let h = heard(&v);
    assert!(h.contains("a plan he'll count on, not a promise"), "{h}");
    let w = g.world.as_mut().unwrap();
    assert_eq!(w.folk.promises.len(), promises, "nothing on his promise ledger");
    let x = w.folk.plans.last().expect("kept").clone();
    assert!(x.to == him && x.what.is_some() && x.end.is_none(), "{x:?}");
    w.today = w.today.add(3);
    let page = g.call("people_player", &serde_json::json!({ "id": him })).unwrap();
    let row = &page["plans"][0];
    assert!(row["what"].as_str().unwrap().contains("a starting job") && row["words"] == x.words, "{row}");
    // The next talk: he brings it, as a plan.
    let id = talk(&mut g, him, "future");
    line(&mut g, &f, id, ear(vec![], vec![], false), "Morning, Coach.", "Morning.");
    let card = last(&f, VOICE);
    assert!(card.contains("the coach told you his plan") && card.contains(&x.words), "{card}");
    // Told he has no future here, it's gone, and he heard it from you.
    let v = line(
        &mut g,
        &f,
        id,
        ear(vec![act("future", "no_future", "", "")], vec![], false),
        "Then why'd you tell me that?",
        "I don't see a spot for you here next year.",
    );
    assert_eq!(v["state"], "done");
    let end = g.world.as_ref().unwrap().folk.plans[0].end;
    assert!(matches!(end, Some((afm_engine::world::folk::plans::End::Changed, _))), "{end:?}");
}

/// What a line's plans are, for him to count on: the plan acts that name
/// their kind and what the game took from a promise for a plan. A hope, a
/// settled word and your word given aren't.
#[test]
fn hopes_and_promises_are_no_plan_he_counts_on() {
    use super::super::ear::{Tags, reply};
    use afm_engine::positions::Position;
    let kinds = |acts: Vec<Value>, line: &str| {
        let v = serde_json::json!({ "acts": acts, "hits": [], "dodged": false, "not_talk": false });
        let tags = Tags { today: afm_engine::calendar::Date::ymd(2038, 1, 1), pos: Some(Position::CB), more: None };
        tags.plans(&reply(&v).unwrap(), &Default::default(), line, false)
    };
    let said = |a: &str, what: &str, words: &str| {
        let mut x = act(a, what, "", "");
        x["words"] = words.into();
        x
    };
    let start = |a: &str, line: &str| kinds(vec![said(a, "start", line)], line).len();
    assert_eq!(start("plan", "I see you starting next year"), 1);
    assert_eq!(start("promise", "I see you starting next year"), 1, "heard as a promise, said as a plan");
    assert_eq!(start("promise", "you'll start next year"), 0, "settled: a promise");
    assert_eq!(start("plan", "I'm hoping you start next year"), 0, "a hope");
    assert_eq!(start("plan", "maybe you start next year"), 0);
    assert_eq!(start("plan", "I want to decide by Friday whether you start"), 0, "not decided");
    assert_eq!(kinds(vec![said("plan", "", "keep working")], "We'll keep working").len(), 0, "nothing for him");
    // What the ear puts in the value is a condition only when the line sets
    // one.
    let cond = |line: &str, value: &str| {
        let mut x = said("plan", "touches", line);
        x["value"] = value.into();
        kinds(vec![x], line)[0].read.condition.clone()
    };
    assert_eq!(cond("The plan is to get you around 15 carries a game", "15 carries a game"), "");
    assert_eq!(cond("If you have a good spring, the plan is more carries", "a good spring"), "practice");
    // A move names its spot, in the value or in the words.
    let mut to = said("plan", "position", "move you to safety");
    let p = kinds(vec![to.clone()], "My plan is to move you to safety");
    assert_eq!(p[0].read.position, Some(Position::S.index() as u8));
    to["value"] = "S".into();
    let p = kinds(vec![to], "My plan is to move you to safety");
    assert_eq!((p[0].read.position, p[0].read.condition_words.as_str()), (Some(Position::S.index() as u8), ""));
    // As a promise it names the spot too, with the condition after it.
    let heard = |value: &str, words: &str| {
        let mut x = said("promise", "position", words);
        x["value"] = value.into();
        let v = serde_json::json!({ "acts": [x], "hits": [], "dodged": false, "not_talk": false });
        let tags = Tags { today: afm_engine::calendar::Date::ymd(2038, 1, 1), pos: Some(Position::CB), more: None };
        let p = tags.promises(&reply(&v).unwrap(), &Default::default()).remove(0);
        (p.position, p.condition, p.condition_words)
    };
    let at = |p: Position| Some(p.index() as u8);
    assert_eq!(heard("S", "I'll move you to safety"), (at(Position::S), "".into(), "".into()));
    assert_eq!(heard("CB", "nobody moves you to safety").0, at(Position::CB));
    assert_eq!(
        heard("wide receiver, if he keeps his grades up", "you'll play receiver"),
        (at(Position::WR), "grades".into(), "if he keeps his grades up".into())
    );
    assert_eq!(heard("", "you'll play safety for us").0, at(Position::S));
    assert_eq!(heard("", "I won't move you to safety").0, None, "no new spot");
    assert_eq!(heard("once you gain ten pounds", "you'll play DT").1, "body");
}

/// A plan that gives him a number is one he holds you to, whether or not
/// the ear named its kind (it left it empty on one snap count in two).
#[test]
fn a_snap_count_is_a_plan_whatever_the_ear_calls_it() {
    use super::super::ear::{Tags, count_said, more_snaps, reply};
    use afm_engine::positions::Position;
    use afm_engine::world::folk::usage::What;
    let said = |x: &str| count_said(x).map(|(k, n, share, most)| (k, (n * 100.0).round() / 100.0, share, most));
    for (words, want) in [
        ("30 snaps a game", ("snaps", 30.0, false, false)),
        ("I've got you down for about thirty-five snaps", ("snaps", 35.0, false, false)),
        ("25-30 snaps a game", ("snaps", 25.0, false, false)),
        ("somewhere between 25 and 30 snaps", ("snaps", 25.0, false, false)),
        ("half the snaps", ("snaps", 0.5, true, false)),
        ("half of our defensive snaps", ("snaps", 0.5, true, false)),
        ("60% of the snaps", ("snaps", 0.6, true, false)),
        ("two thirds of the snaps", ("snaps", 0.67, true, false)),
        ("no more than 40 snaps a game", ("snaps", 40.0, false, true)),
        ("get you 15 carries a game", ("carries", 15.0, false, false)),
        ("eight targets a game", ("targets", 8.0, false, false)),
        ("the majority of the snaps", ("snaps", 0.5, true, false)),
        ("30 or more snaps a game", ("snaps", 30.0, false, false)),
    ] {
        assert_eq!(said(words), Some(want), "{words}");
    }
    for words in
        ["more snaps", "400 snaps this season", "30 snaps in practice", "250 carries", "you're the one with snaps"]
    {
        assert_eq!(said(words), None, "{words}");
    }
    // More, with no number, is on top of what he plays now.
    assert_eq!(said("3 sessions a week and i'll get you more snaps"), None);
    for (words, want) in [
        ("i'll get you more snaps", true),
        ("you'll see more playing time", true),
        ("if you show me in practice, i'll get you more snaps", true),
        ("there won't be any more snaps", false),
        ("more snaps in practice", false),
        ("30 snaps a game", false),
    ] {
        assert_eq!(more_snaps(words), want, "{words}");
    }
    let plans = |what: &str, words: &str, line: &str, pos: Position| {
        let mut x = act("plan", what, "", "");
        x["words"] = words.into();
        let v = serde_json::json!({ "acts": [x], "hits": [], "dodged": false, "not_talk": false });
        let tags = Tags { today: afm_engine::calendar::Date::ymd(2038, 1, 1), pos: Some(pos), more: None };
        tags.plans(&reply(&v).unwrap(), &Default::default(), line, false)
    };
    let line = "My plan is to get you on the field for about 30 snaps a game this year.";
    for (what, words) in [("", "30 snaps a game"), ("", "get you on the field more"), ("role", "30 snaps a game")] {
        let p = plans(what, words, line, Position::LB);
        let u = p[0].read.usage.expect("the number");
        assert!(u.what == What::Snaps && u.n == 30.0 && !u.share && !u.most, "{what} {words}: {u:?}");
    }
    assert_eq!(plans("", "30 snaps a game", line, Position::LB)[0].read.kind, "usage");
    // A hope is still a hope, and a number not for his spot is nothing.
    assert!(plans("", "30 snaps", "I'm hoping to get you 30 snaps a game", Position::LB).is_empty());
    assert!(plans("", "15 carries", "I plan on 15 carries a game", Position::LB).is_empty());
}

/// A plan for the football the team plays is one a man counts on too: which
/// style, and which way, read from your words; the ear has no kind for it.
#[test]
fn a_plan_for_the_teams_football_names_its_style() {
    use super::super::ear::{Tags, reply, style_said};
    use afm_engine::positions::Position;
    use afm_engine::world::folk::usage::{BLITZ, MAN, NO_HUDDLE, PLAY_ACTIONS, RUN, What};
    let said = |x: &str| style_said(x, x).map(|u| (u.kind, !u.most));
    for (words, want) in [
        ("We're going to blitz a lot more this year", (BLITZ, true)),
        ("we'll be bringing more pressure", (BLITZ, true)),
        ("We won't blitz as much", (BLITZ, false)),
        ("we're cutting back on the blitz, we blitz less", (BLITZ, false)),
        ("our defense is going to play more man coverage", (MAN, true)),
        ("we'll play more zone", (MAN, false)),
        ("We're going to run the ball more", (RUN, true)),
        ("we're going to throw the ball a lot more", (RUN, false)),
        ("we're airing it out this year", (RUN, false)),
        ("we're going no-huddle", (NO_HUDDLE, true)),
        ("we want to slow the tempo", (NO_HUDDLE, false)),
        ("you'll see more play-action from us", (PLAY_ACTIONS, true)),
    ] {
        assert_eq!(said(words), Some(want), "{words}");
    }
    for words in [
        "we'll blitz more this week",
        "we're going to blitz",
        "you'll blitz more for us",
        "we're going to throw the ball to you more",
        "we'll be better",
        "they blitz more than anyone",
        "we need more man to man talks like this one in the film room, not less",
    ] {
        assert_eq!(said(words), None, "{words}");
    }
    let plans = |acts: Vec<(&str, &str)>, line: &str| {
        let acts: Vec<Value> = acts
            .into_iter()
            .map(|(a, words)| {
                let mut x = act(a, "", "", "");
                x["words"] = words.into();
                x
            })
            .collect();
        let v = serde_json::json!({ "acts": acts, "hits": [], "dodged": false, "not_talk": false });
        let tags = Tags { today: afm_engine::calendar::Date::ymd(2038, 1, 1), pos: Some(Position::LB), more: None };
        tags.plans(&reply(&v).unwrap(), &Default::default(), line, false)
    };
    // Beside a number of his own, both are kept.
    let line = "I've got you down for 30 snaps a game, and we're going to blitz a lot more.";
    let p = plans(vec![("plan", "30 snaps a game"), ("plan", "blitz a lot more")], line);
    let what: Vec<What> = p.iter().filter_map(|x| x.read.usage).map(|u| u.what).collect();
    assert_eq!(what, vec![What::Snaps, What::Style], "{p:?}");
}
