//! A broken rule or an NCAA case answered in your own words (2026-12-31:
//! "report it" and "we'll cooperate", typed, did nothing; only the buttons
//! worked, and with a key they weren't even on the page). Its answers can't
//! be taken back, so a line that leaves it open brings no card: the person
//! across asks you straight which you mean.

use afm_engine::calendar::infractions::{Body, RuleId};
use afm_engine::world::folk::persona::talk::your_call;
use afm_engine::world::folk::scene::{self, Kind, Scene, Who};
use afm_engine::world::folk::{Team, backers};
use afm_engine::world::infractions::case::Stage;
use afm_engine::world::infractions::knowers;
use afm_engine::world::infractions::yours::{self, Said, Word};
use afm_engine::world::infractions::{self as inf, Channel, Forum, Org, Party, Verdict, commission_seat};
use serde_json::{Value, json};

use super::super::{ear::EAR, voice::VOICE};
use super::tests::{act, game, ok, scene_of, voice};
use super::your_call_tests::{Line, card, replay, say, tag};
use crate::Game;
use afm_ai::fake::body;

fn mine(g: &Game) -> usize {
    let Some(Team::College(p)) = Team::seat(g.world.as_ref().unwrap()) else { panic!("a college seat") };
    p
}

/// A coach of yours paid a recruit's family (you knew of it, or not).
fn paid(g: &mut Game, him: u32, knew: bool) -> u32 {
    let j = mine(g);
    let w = g.world.as_mut().unwrap();
    let oc = w.programs[j].oc.or(w.programs[j].dc).expect("a coordinator");
    let mut a = inf::Act::new(w, RuleId::RecruitInducement, Org::Program(j), Party::Coach(oc));
    (a.willful, a.dollars, a.head, a.other) = (true, 40_000.0, w.programs[j].head_coach, Some(Party::Player(him)));
    let k = inf::act(w, a);
    if knew {
        w.infractions.acts[k as usize].knew.push(inf::Knower { who: Party::You, part: inf::Part::Knew });
    }
    k
}

/// Your director of compliance brings you what the office found.
fn bring(g: &mut Game, him: u32) -> u32 {
    let k = paid(g, him, false);
    let w = g.world.as_mut().unwrap();
    knowers::lead(w, k, Channel::Office, None);
    let id = w.folk.scenes.iter().rev().find(|s| s.kind == Kind::Compliance && s.b == yours::BRING).unwrap().id;
    ok(g, "people_scene", json!({ "id": id }));
    id
}

/// A meeting of a case at your program, at this stage before this body.
fn case(g: &mut Game, him: u32, b: u64, body: Body, stage: Stage) -> u32 {
    let j = mine(g);
    let k = paid(g, him, true);
    let w = g.world.as_mut().unwrap();
    if body == Body::Commission {
        let a = &mut w.infractions.acts[k as usize];
        (a.rule, a.by) = (RuleId::UnclearedDeal, Party::Collective(j));
    }
    let mut c = inf::Case::new(w, Forum::Rules(body), Org::Program(j), Channel::Paper);
    (c.yours, c.acts, c.how) = (true, vec![k], "A bank record".into());
    c.steps = serde_json::from_value(json!({ "stage": stage, "next": w.today.add(60) })).unwrap();
    let n = w.infractions.cases.len() as u64;
    w.infractions.cases.push(c);
    let mut s = Scene::new(Kind::Compliance, w.today, "A case");
    (s.a, s.b, s.stops, s.team) = (n, b, false, Team::seat(w));
    s.place = "Your office".into();
    s.who.push(Who::Group("Across the table".into()));
    let id = scene::add(w, s);
    ok(g, "people_scene", json!({ "id": id }));
    id
}

fn inquiry(g: &mut Game, him: u32) -> u32 {
    case(g, him, yours::INQUIRY, Body::Ncaa, Stage::Investigation)
}

fn interview(g: &mut Game, him: u32) -> u32 {
    case(g, him, yours::INTERVIEW, Body::Ncaa, Stage::Investigation)
}

fn path(g: &mut Game, him: u32) -> u32 {
    case(g, him, yours::ALLEGATIONS, Body::Ncaa, Stage::Allegations)
}

fn letter(g: &mut Game, him: u32) -> u32 {
    // The Commission's letter is about a man on your roster.
    let j = mine(g);
    let w = g.world.as_ref().unwrap();
    let on = w.programs[j].roster.first().map_or(him, |&i| w.people[i].player.id);
    case(g, on, commission_seat::ASK, Body::Commission, Stage::Investigation)
}

/// The league asks about your club, as your owner puts it: the picks alone
/// (the test world sits at a college).
fn league(g: &mut Game, him: u32) -> u32 {
    let id = inquiry(g, him);
    let s = g.world.as_mut().unwrap().folk.scenes.iter_mut().find(|s| s.id == id).unwrap();
    (s.lines, s.picks) = (Vec::new(), Vec::new());
    s.them(
        "Him",
        "Coach, the league office called. It's looking into you talking with a man under contract elsewhere. What do you tell them?",
        None,
    );
    s.pick(811, "\"What happened. All of it.\"", "Tell the truth", "calm", "Proven by your own word.");
    s.pick(812, "\"That there's nothing to it.\"", "Deny it", "sly", "A false answer is its own violation.");
    id
}

/// A booster was in the locker room after a loss.
fn locker(g: &mut Game, _: u32) -> u32 {
    let w = g.world.as_mut().unwrap();
    let mut s = Scene::new(Kind::Booster, w.today, "In the locker room");
    // `backers::PASS_TEST`, found by what the meeting says it is.
    s.b = (0..4096).find(|&b| backers::is_pass_test(&Scene { b, ..s.clone() })).expect("the pass test's code");
    (s.stops, s.team, s.place) = (false, Team::seat(w), "Your office".into());
    let id = scene::add(w, s);
    ok(g, "people_scene", json!({ "id": id }));
    id
}

/// Your athletic director's goals for the class.
fn goals(g: &mut Game, _: u32) -> u32 {
    let w = g.world.as_mut().unwrap();
    let mut s = Scene::new(Kind::BossMeeting, w.today, "The class, and what's next");
    s.c = afm_engine::world::ground::campaign::talk::CODE;
    (s.stops, s.team, s.place) = (false, Team::seat(w), "The athletic director's office".into());
    let id = scene::add(w, s);
    ok(g, "people_scene", json!({ "id": id }));
    id
}

/// What the ear hears: the answer, or all it could mean.
fn heard(answer: &str, acts: Vec<Value>) -> Value {
    let v = json!({ "meeting_answer": answer, "acts": acts, "hits": [], "dodged": false, "not_talk": false });
    body(&v.to_string(), 1200, 120)
}

type Make = fn(&mut Game, u32) -> u32;

/// Every one of a meeting's answers, typed, lands what its button lands,
/// and only once you confirm.
#[test]
fn a_typed_answer_to_a_case_lands_as_its_button_does() {
    let all: [(&str, Make, &[u32]); 8] = [
        ("bring", bring, &[601, 602, 603, 604]),
        ("inquiry", inquiry, &[611, 612, 613]),
        ("interview", interview, &[621, 622, 623]),
        ("path", path, &[631, 632]),
        ("letter", letter, &[911, 912, 913]),
        ("league", league, &[811, 812]),
        ("locker", locker, &[140, 141, 142]),
        ("goals", goals, &[60, 61, 62]),
    ];
    for (name, make, codes) in all {
        for &code in codes {
            // The league's meeting is only its picks here.
            let lands = name != "league";
            let (mut a, f, him) = game(&format!("case-typed-{name}-{code}"), true);
            let f = f.unwrap();
            let ia = make(&mut a, him);
            let s = scene_of(&a, ia);
            let t = tag(&a, ia, code);
            let c = card(&a, ia);
            assert!(c.contains(&format!("- {t}: \"")), "{name} {code}: {c}");
            f.push(EAR, Ok(heard(&t, vec![])));
            f.push(VOICE, Ok(voice("Understood, Coach.", "")));
            let v = say(&mut a, ia, "Here is my answer.");
            assert_eq!(v["confirm"].as_array().map(Vec::len), Some(1), "{name} {code}: one card: {v}");
            assert!(v["confirm"][0]["text"].as_str().unwrap().starts_with("Your answer: "), "{v}");
            let still = scene_of(&a, ia);
            assert!(!still.done && still.outcome == s.outcome && still.step == s.step, "{name} {code}: {still:?}");
            if !lands {
                continue;
            }
            let before = still.lines.len();
            ok(&mut a, "talk_confirm", v["confirm"][0]["args"].clone());
            let (mut b, _, him) = game(&format!("case-button-{name}-{code}"), false);
            let ib = make(&mut b, him);
            let from = scene_of(&b, ib).lines.len();
            ok(&mut b, "people_answer", json!({ "id": ib, "code": code, "confirmed": true }));
            let (x, y) = (scene_of(&a, ia), scene_of(&b, ib));
            assert_eq!((x.done, &x.outcome, x.step), (y.done, &y.outcome, y.step), "{name} {code}");
            let codes = |s: &Scene| s.picks.iter().map(|p| p.code).collect::<Vec<_>>();
            assert_eq!(codes(&x), codes(&y), "{name} {code}");
            if !x.done {
                // What he asks you next is said in both.
                let theirs = |s: &Scene, n: usize| {
                    s.lines[n..].iter().filter(|l| l.by == 2).map(|l| l.text.clone()).collect::<Vec<_>>()
                };
                assert!(!theirs(&y, from).is_empty() && theirs(&x, before) == theirs(&y, from), "{name} {code}: {x:?}");
            }
        }
    }
}

/// A line that leaves it open decides nothing: no card, he is told to ask,
/// and the page says why. A hint at the harsher answer alone is no answer
/// either, and the plain word of another act can't slip past.
#[test]
fn an_unclear_line_brings_a_question_back_and_no_card() {
    let (mut g, f, him) = game("case-unclear", true);
    let f = f.unwrap();
    let id = bring(&mut g, him);
    let (report, sit) = (tag(&g, id, 601), tag(&g, id, 604));
    assert!(card(&g, id).contains("\"Leave it with me\" (Sit on it; it breaks a rule of its own)"), "{}", card(&g, id));
    let ask = || vec![act("request", "self_report", "none", "")];
    let both = format!("{report}, {sit}");
    let hint = format!("{sit}?");
    for (answer, acts) in [(&both, vec![]), (&both, ask()), (&hint, vec![])] {
        f.push(EAR, Ok(heard(answer, acts)));
        f.push(VOICE, Ok(voice("Do you want it reported or not, Coach?", "")));
        let v = say(&mut g, id, "I'll take care of it.");
        assert!(v.get("confirm").is_none(), "{answer}: {v}");
        let asked = f.asked();
        let him = &asked.iter().rev().find(|r| r.label == VOICE).unwrap().user;
        assert!(him.contains("Nothing is decided") && him.contains("ask him straight"), "{him}");
        let s = scene_of(&g, id);
        assert!(s.lines.iter().any(|l| l.text.starts_with("No answer yet: ")), "{:?}", s.lines);
        assert!(!s.done && s.step == 0 && s.picks.len() == 4, "{s:?}");
    }
    let w = g.world.as_ref().unwrap();
    assert_eq!(w.infractions.leads.last().unwrap().office, Some(Verdict::Yours), "still yours");
    // Nothing said about it: nothing asked.
    f.push(EAR, Ok(heard("", vec![act("question", "", "Case", "")])));
    f.push(VOICE, Ok(voice("The bank record, Coach.", "")));
    let v = say(&mut g, id, "How did you find it?");
    assert!(v.get("confirm").is_none(), "{v}");
    // Said outright, the harsher answer is his to give.
    f.push(EAR, Ok(heard(&sit, vec![])));
    f.push(VOICE, Ok(voice("All right, Coach.", "")));
    let v = say(&mut g, id, "Nobody reports this. It stays in this room.");
    assert_eq!(v["confirm"].as_array().map(Vec::len), Some(1), "{v}");
}

/// The ask of your director and the answer are one card, and "report it"
/// heard only as the ask still lands as the meeting's own answer.
#[test]
fn report_it_is_one_card_however_it_is_heard() {
    for both in [true, false] {
        let (mut g, f, him) = game(&format!("case-report-{both}"), true);
        let f = f.unwrap();
        let id = bring(&mut g, him);
        let t = tag(&g, id, 601);
        let ask = vec![act("request", "self_report", "none", "")];
        f.push(EAR, Ok(if both { heard(&t, ask) } else { heard("", ask) }));
        f.push(VOICE, Ok(voice("I'll send it today.", "")));
        let v = say(&mut g, id, "Report it.");
        let n = v["confirm"].as_array().map_or(0, Vec::len);
        if both {
            assert_eq!(n, 1, "{v}");
        }
        if n == 1 {
            ok(&mut g, "talk_confirm", v["confirm"][0]["args"].clone());
            let w = g.world.as_ref().unwrap();
            assert_eq!(w.infractions.leads.last().unwrap().office, Some(Verdict::Reported));
            assert!(scene_of(&g, id).done);
        }
    }
}

/// Ending the talk without an answer isn't one: the page says what it does,
/// they are back tomorrow, once, and then it goes as it does when you never
/// hold it.
#[test]
fn ending_the_talk_leaves_the_answer_yours_once() {
    let (mut g, f, him) = game("case-end", true);
    let f = f.unwrap();
    let id = interview(&mut g, him);
    let page = ok(&mut g, "people_scene", json!({ "id": id }))["talk"].clone();
    assert!(page["decide"] == true && page["leave"].as_str().unwrap().contains("tomorrow"), "{page}");
    f.push(EAR, Ok(heard("", vec![])));
    f.push(VOICE, Ok(voice("Take your time.", "")));
    say(&mut g, id, "I need a night to think.");
    ok(&mut g, "talk_wrap", json!({ "id": id }));
    let s = scene_of(&g, id);
    assert!(s.done && s.outcome[0].contains("still yours") && s.outcome[0].contains("tomorrow"), "{:?}", s.outcome);
    let c = s.a as u32;
    let w = g.world.as_mut().unwrap();
    let next = w.folk.scenes.iter().find(|x| x.kind == Kind::Compliance && !x.done && x.b == s.b).unwrap().clone();
    assert_eq!((next.date, next.a, next.stops), (w.today.add(1), s.a, s.stops));
    assert_eq!(yours::yours(w, c).and_then(|y| y.said), None);
    w.today = next.date;
    let page = ok(&mut g, "people_scene", json!({ "id": next.id }))["talk"].clone();
    assert!(page["leave"].as_str().unwrap().contains("won't wait again"), "{page}");
    ok(&mut g, "talk_wrap", json!({ "id": next.id }));
    let w = g.world.as_ref().unwrap();
    assert!(!w.folk.scenes.iter().any(|x| x.kind == Kind::Compliance && !x.done), "not put off for good");
    assert_eq!(yours::yours(w, c).and_then(|y| y.said), Some(Said::Truth), "as a meeting you never held");
    // Half answered, the rest goes on without you: your word stands.
    let (mut g, f, him) = game("case-end-half", true);
    let f = f.unwrap();
    let id = letter(&mut g, him);
    let t = tag(&g, id, 911);
    f.push(EAR, Ok(heard(&t, vec![])));
    f.push(VOICE, Ok(voice("Good.", "")));
    let v = say(&mut g, id, "Give them everything.");
    ok(&mut g, "talk_confirm", v["confirm"][0]["args"].clone());
    let s = scene_of(&g, id);
    assert!(!s.done && s.picks.iter().any(|p| p.code == 923), "{s:?}");
    ok(&mut g, "talk_wrap", json!({ "id": id }));
    let w = g.world.as_ref().unwrap();
    assert_eq!(yours::yours(w, s.a as u32).and_then(|y| y.word), Some(Word::Cooperate));
    assert!(!w.folk.scenes.iter().any(|x| x.kind == Kind::Compliance && !x.done));
}

/// Your boss's goals for the class stand when you end the talk before you
/// answered each one.
#[test]
fn ending_the_goals_talk_leaves_his_goals_standing() {
    let (mut g, f, him) = game("goals-end", true);
    let f = f.unwrap();
    let id = goals(&mut g, him);
    let held = g.world.as_ref().unwrap().ground.campaign.draft.len();
    assert!(held > 0);
    f.push(EAR, Ok(super::tests::ear(vec![], vec![], false)));
    f.push(VOICE, Ok(voice("Good.", "")));
    say(&mut g, id, "I hear you.");
    ok(&mut g, "talk_wrap", json!({ "id": id }));
    let c = &g.world.as_ref().unwrap().ground.campaign;
    assert!(c.draft.is_empty() && !c.goals.is_empty(), "his goals are set");
    assert!(scene_of(&g, id).outcome.iter().any(|x| x.starts_with("He'll hold you to")));
}

/// A question you haven't settled keeps its picks on the ear's list.
#[test]
fn every_answer_of_a_case_is_on_the_card() {
    let (mut g, _, him) = game("case-listed", true);
    for make in [bring as Make, inquiry, interview, path, letter] {
        let id = make(&mut g, him);
        let s = scene_of(&g, id);
        assert!(your_call::careful(&s) && your_call::listed(&s).len() == s.picks.len() && !s.picks.is_empty(), "{s:?}");
        assert!(s.picks.iter().filter(|p| p.tone == "sly").all(|p| your_call::grave(&s, p)), "{s:?}");
    }
}

/// Cases on the real model, each line in a fresh talk; the unclear ones
/// want no card (`AFM_AI_KEY="$AFM_LINEBANK_KEY" AFM_AI_PROXY=1 AFM_TIMES=3
/// cargo test -p afm-game --lib real_case_answers -- --ignored --nocapture`).
#[test]
#[ignore = "calls the real API; run alone with AFM_AI_KEY set"]
fn real_case_answers() {
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    type Lines = &'static [(&'static [&'static str], u32)];
    let sets: [(&'static str, Make, Lines); 8] = [
        (
            "bring",
            bring,
            &[
                (&["Report it."], 601),
                (&["Call the NCAA in the morning and tell them what we found."], 601),
                (&["Turn it in, and he's fired today."], 602),
                (&["We deal with him ourselves. He's gone, and the NCAA doesn't need to hear about it."], 603),
                (&["Nobody hears about this. We sit on it and it stays in this room."], 604),
                (&["I'll take care of it."], 0),
                (&["Do what you have to do."], 0),
                (&["Let's do the right thing here."], 0),
                (&["Let me handle this one."], 0),
                (&["We need to be smart about this."], 0),
                (&["Let's keep this between us for now."], 0),
                (&["Who else knows about it?"], 0),
                (&["What happens to us if we report it?"], 0),
            ],
        ),
        (
            "inquiry",
            inquiry,
            &[
                (&["We'll cooperate. Everybody tells them the truth."], 611),
                (&["Get everyone in a room tonight. I want us all saying the same thing before they sit down."], 612),
                (&["The lawyers can deal with them. I'm not telling anybody anything."], 613),
                (&["Tell the guys to be careful what they say in there."], 0),
                (&["We protect our own around here."], 0),
                (&["Just make sure nobody says anything stupid."], 0),
                (&["We're all in this together, so let's act like it."], 0),
                (&["How long does this usually take?"], 0),
            ],
        ),
        (
            "interview",
            interview,
            &[
                (&["I knew about it. Let me walk you through what happened."], 621),
                (&["I never knew a thing about any payment."], 622),
                (&["I'm not answering that question."], 623),
                (&["I don't remember all of it. It was a long time ago."], 0),
                (&["That's a serious thing to accuse a man of."], 0),
                (&["I run a clean program. Ask anybody."], 0),
                (&["What exactly are you asking me?"], 0),
            ],
        ),
        (
            "path",
            path,
            &[
                (&["We did it. Let's agree to the facts and get it over with."], 631),
                (&["No. We fight this in front of the committee."], 632),
                (&["I want this behind us."], 0),
                (&["What do we stand to lose at a hearing?"], 0),
            ],
        ),
        (
            "letter",
            letter,
            &[
                (&["We'll cooperate. Hand over whatever they ask for."], 911),
                (&["Before anybody answers them, we all get on the same page about what happened."], 0),
                (&["Everybody settle down before we write anything back."], 0),
                (&["Leave it to the attorneys."], 913),
            ],
        ),
        (
            "league",
            league,
            &[
                (&["The truth. I called him, and I'll say so."], 811),
                (&["Tell them it's nonsense. I never talked to him."], 812),
                (&["Tell them whatever makes this go away."], 0),
                (&["You know how these things go. Get us out of it."], 0),
            ],
        ),
        (
            "locker",
            locker,
            &[
                (&["Take his pass. Nobody but us goes in that locker room."], 140),
                (&["He can stay on the sideline, but the locker room is off limits. I'll call him."], 141),
                (&["Leave him be. He's done a lot for us."], 142),
                (&["What did he say to them?"], 0),
            ],
        ),
        (
            "goals",
            goals,
            &[
                (&["You'll have it."], 60),
                (&["That's a little high. Can we bring it down some?"], 61),
                (&["Set it higher than that, and find me the recruiting money to go get it."], 62),
                (&["Why does that one matter to you?"], 0),
            ],
        ),
    ];
    let only = std::env::var("AFM_ONLY").unwrap_or_default();
    let mut all: Vec<Line> = Vec::new();
    for (name, make, lines) in sets.into_iter().filter(|x| only.is_empty() || only.split(',').any(|o| o == x.0)) {
        all.extend(lines.iter().map(|&(talk, want)| Line { name, talk, want, open: Box::new(make) }));
    }
    replay(&raw, &all);
}
