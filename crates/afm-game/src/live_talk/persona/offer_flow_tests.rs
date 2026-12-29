//! Recruit negotiation on the fake (`docs/design/recruit-negotiation.md`):
//! an offer that is his number to commit is a same-day yes and he commits
//! on your confirm; one that leads his list short of it keeps the talk open
//! and he says honestly what would get him there, his number last and never
//! below it; stopping short ends warmly and costs nothing; a raise while
//! his family decides replaces the first number; a rival who moves is a
//! call before their answer; a sole offer is never a lowball; a bare
//! "commit" with no offer out lists what he'd need. The gaps after it: a
//! transfer nobody else wants weighs your money (an engine test), his
//! brother's offer is on his path before money, a number past your budget
//! is named but never on the table, and once he commits no visit stands
//! between you.

use afm_engine::same::Same;
use std::sync::Arc;

use afm_ai::Fake;
use afm_engine::world::background::Decider;
use afm_engine::world::data::Division;
use afm_engine::world::folk::persona::deals;
use afm_engine::world::folk::persona::talk::{self as ptalk, recruit};
use afm_engine::world::folk::persona::terms::{Give, Offer, Request, Valuing, Weighed};
use afm_engine::world::folk::persona::{Them, wants::Willing};
use afm_engine::world::folk::scene::{self, Kind, Scene, Who};
use afm_engine::world::front_office::college as fc;
use afm_engine::world::front_office::offer_read;
use afm_engine::world::seat::Job;
use afm_engine::world::{Stage, World, WorldOptions};
use serde_json::{Value, json};

use super::super::voice::VOICE;
use super::recruit_tests::{act, ear, home, ok, say, scene_of};
use crate::Game;

/// A recruit's numbers in the tiny world: to lead his list, and to commit
/// to you today, in money a year (from a rival's offer he holds).
#[derive(Clone, Copy, Debug)]
pub(super) struct Numbers {
    pub(super) lead: f64,
    pub(super) commit: f64,
}

fn you() -> afm_engine::world::seat::You {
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

/// A tiny world at an FBS college with this year's seniors.
pub(super) fn world() -> (World, usize) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    // An FBS school that may pay NIL: the service academies can't.
    let mine = w
        .programs
        .iter()
        .position(|p| p.division == Division::FBS && !afm_engine::world::ncaa::service_academy(p))
        .unwrap();
    w.start_career(&you(), Job::College(mine), 7);
    w.add_class_aged(17);
    // Room in your NIL budget for any number he names (the tiny world's
    // collective holds nothing).
    w.programs[mine].collective.budget = 50_000_000.0;
    (w, mine)
}

/// The money a year at which `ok` first holds, in 5,000 steps up to his
/// position's top (None: no money does it).
fn least(w: &World, him: Them, ok: impl Fn(&offer_read::OfferRead) -> bool) -> Option<f64> {
    let top = afm_engine::world::ncaa::position_nil_max(afm_engine::positions::Position::QB);
    let mut m = 0.0;
    while m <= top {
        let o = money(m);
        if deals::offer_stands(w, him, &o).is_some_and(|(_, r)| ok(&r)) {
            return Some(m);
        }
        m += 5_000.0;
    }
    None
}

fn money(m: f64) -> Offer {
    Offer {
        gives: vec![Give::Money(m)],
        words: format!("{} a year in NIL", afm_engine::world::folk::persona::terms::money_words(m)),
        ..Offer::default()
    }
}

/// Every senior of `decider` with one rival FBS offer and yours: each one's
/// numbers when money first leads his list and first makes him commit,
/// with the lead short of the commit (so there is room between them).
pub(super) fn candidates(w: &mut World, mine: usize, decider: Option<Decider>) -> Vec<(usize, Numbers)> {
    // The rival is the FBS school with the smallest name that offers
    // anyone (an academy offers only to boys who apply), so your offer can
    // lead his list.
    let rival = (0..w.programs.len())
        .filter(|&k| {
            let p = &w.programs[k];
            k != mine && p.division == Division::FBS && !afm_engine::world::ncaa::service_academy(p)
        })
        .min_by(|&a, &b| w.programs[a].prestige.same_cmp(&w.programs[b].prestige))
        .unwrap();
    let year = w.people.iter().filter(|p| p.stage == Stage::HighSchool).map(|p| p.class_of).min().unwrap();
    let kids: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool && p.class_of == year && decider.is_none_or(|d| p.family().decider == d)
        })
        .collect();
    let mut out = Vec::new();
    for i in kids {
        let id = w.people[i].player.id;
        {
            let p = &mut w.people[i];
            p.cal.offers.clear();
            p.cal.early_offers.clear();
            p.cal.commit = None;
            p.cal.offers.push(rival);
        }
        if fc::add(w, id).is_err() || fc::offer(w, id).is_err() {
            continue;
        }
        let him = Them::Player(id);
        let lead = least(w, him, |r| r.leads(deals::RECRUIT_MARGIN));
        let commit = least(w, him, |r| r.commits());
        if let (Some(lead), Some(commit)) = (lead, commit)
            && commit > lead + 10_000.0
        {
            out.push((i, Numbers { lead, commit }));
        }
    }
    out
}

/// A talk of `kind` with recruit `i`.
pub(super) fn talk_with(w: World, mine: usize, i: usize, kind: Kind, name: &str) -> (Game, Arc<Fake>, u32) {
    let mut w = w;
    let id = w.people[i].player.id;
    let mut s = Scene::new(kind, w.today, "A talk".to_string());
    s.a = id as u64;
    s.b = mine as u64;
    s.who = vec![Who::Player(id)];
    let sid = scene::add(&mut w, s);
    let mut g = Game::new(home(name));
    g.world = Some(w);
    let f = Arc::new(Fake::new());
    g.ai.use_fake(f.clone());
    g.call("people_scene", &json!({ "id": sid })).unwrap();
    (g, f, sid)
}

fn offer_act(m: f64) -> Value {
    let mut a = act("offer", "", "", "");
    a["deal"] = json!("Nil");
    a["words"] = json!(format!("{} a year in NIL", afm_engine::world::folk::persona::terms::money_words(m)));
    a["gives"] = json!([{ "give": "money", "number": m, "who": "" }]);
    a
}

fn voice_card(f: &Fake) -> String {
    f.asked().into_iter().rev().find(|r| r.label == VOICE).map(|r| r.user).unwrap_or_default()
}

fn trust(g: &Game, sid: u32) -> f32 {
    ptalk::trust_of(g.world.as_ref().unwrap(), Them::Player(scene_of(g, sid).a as u32))
}

/// The measure (the brief's): every recruit offered his number to commit
/// gets a same-day yes, never "let me talk to my mom", and commits on your
/// confirm when your class has a place for him; and a sole offer is never
/// a lowball, however far under his market.
#[test]
fn his_number_is_a_same_day_yes_and_a_sole_offer_is_never_a_lowball() {
    let (mut w, mine) = world();
    let found = candidates(&mut w, mine, None);
    assert!(!found.is_empty(), "the tiny world has seniors money can win");
    let mut same_day = 0;
    for &(i, n) in &found {
        let him = Them::Player(w.people[i].player.id);
        let wd = ptalk::DEALS.weigh(&w, him, &money(n.commit));
        assert_eq!(wd, Weighed::Yes, "his number is a same-day yes: {:?} {n:?}", w.people[i].family().decider);
        same_day += 1;
        // Short of it his family may take days, but it's never a no.
        let short = ptalk::DEALS.weigh(&w, him, &money(n.lead));
        assert!(matches!(short, Weighed::Yes | Weighed::Later(_)), "{short:?}");
    }
    println!("same-day yes at his number: {same_day} of {} recruits money can win", found.len());

    // A sole offer: every senior, offered a token, is never insulted.
    let (mut w, _) = world();
    let year = w.people.iter().filter(|p| p.stage == Stage::HighSchool).map(|p| p.class_of).min().unwrap();
    let kids: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].class_of == year)
        .collect();
    let mut sole = 0;
    for i in kids {
        let id = w.people[i].player.id;
        w.people[i].cal.offers.clear();
        w.people[i].cal.early_offers.clear();
        w.people[i].cal.commit = None;
        if fc::add(&mut w, id).is_err() || fc::offer(&mut w, id).is_err() {
            continue;
        }
        let wd = ptalk::DEALS.weigh(&w, Them::Player(id), &money(1_000.0));
        assert_ne!(wd, Weighed::Lowball, "a sole offer is never a lowball");
        sole += 1;
    }
    println!("sole offers weighed, no lowball: {sole}");
    assert!(sole > 0);
}

/// On the talk: his number is a yes with no wait, and your confirm takes
/// his commitment the same day.
#[test]
fn his_number_in_a_talk_commits_him_on_your_confirm() {
    let (mut w, mine) = world();
    let found = candidates(&mut w, mine, Some(Decider::Parent));
    let Some(&(i, n)) = found.first() else {
        println!("no parent-decided senior money can win in this world");
        return;
    };
    let (mut g, f, sid) = talk_with(w, mine, i, Kind::HomeVisit, "nego-commit");
    let v = say(&mut g, &f, sid, "We can do it.", ear(vec![offer_act(n.commit)], vec![]));
    assert!(voice_card(&f).contains("he'd commit to you today"), "{}", voice_card(&f));
    // Gap 4: nothing else stands between you, a visit least of all.
    let card = voice_card(&f);
    assert!(
        card.contains("nothing else stands between you") || card.contains("not after his official visit"),
        "{card}"
    );
    let c = v["confirm"].as_array().and_then(|c| c.first()).cloned().expect("the offer waits on your confirm");
    assert!(c["stand"]["words"].as_str().is_some_and(|x| x.starts_with("There")), "{c}");
    let r = ok(&mut g, c["cmd"].as_str().unwrap(), c["args"].clone());
    let w = g.world.as_ref().unwrap();
    let committed = w.people[i].cal.commit.is_some_and(|x| x.0 == mine);
    assert!(committed || r.to_string().contains("no place for him"), "he committed on your confirm: {r}");
    assert!(!committed || !r.to_string().contains("get back to you by"), "committed, nothing left to answer: {r}");
    assert!(w.folk.live.persona.owed.is_empty(), "nothing waits on his family");
}

/// Ahead of the others, short of his number: the talk stays open, he says
/// honestly he wasn't planning to commit and names what would get him
/// there, his number once he's said the rest, never below it. Stopping
/// short ends warmly and costs no trust.
#[test]
fn ahead_short_of_his_number_he_says_what_would_get_him_there_and_it_costs_nothing() {
    let (mut w, mine) = world();
    let found = candidates(&mut w, mine, Some(Decider::Himself));
    let Some(&(i, n)) = found.first() else {
        println!("no senior who decides himself money can win in this world");
        return;
    };
    let (mut g, f, sid) = talk_with(w, mine, i, Kind::RecruitCall, "nego-open");
    let before = trust(&g, sid);
    let offer = n.lead + 0.25 * (n.commit - n.lead);
    let v = say(&mut g, &f, sid, "We can do it.", ear(vec![offer_act(offer.round())], vec![]));
    assert_eq!(v["state"], "done", "{v}");
    let card = voice_card(&f);
    assert!(card.contains("wasn't planning to commit"), "{card}");
    assert!(card.contains("ahead for him"), "{card}");
    let c = v["confirm"].as_array().and_then(|c| c.first()).cloned().expect("the offer waits on your confirm");
    assert!(
        c["stand"]["words"].as_str().is_some_and(|x| !x.starts_with("There") && !x.contains("between you")),
        "ahead, short of his number: {c}"
    );
    // Asked what it would take, he answers as he does the ask itself.
    let mut q = act("question", "", "", "");
    q["topic"] = json!("Wants");
    q["words"] = json!("What would it take for you to commit?");
    say(&mut g, &f, sid, "What would it take for you to commit?", ear(vec![q], vec![]));
    let card = voice_card(&f);
    assert!(card.contains("wasn't planning to commit"), "{card}");
    // Ask him to commit, twice: his number comes out, never below it.
    let mut figure = None;
    for _ in 0..3 {
        say(&mut g, &f, sid, "So will you commit?", ear(vec![act("request", "commit", "", "")], vec![]));
        let card = voice_card(&f);
        assert!(!card.contains("see his other schools through"), "{card}");
        if let Some(k) = card.find("about $") {
            let digits: String = card[k + 7..]
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == ',' || *c == 'k' || *c == '.')
                .collect();
            figure = Some(digits);
            break;
        }
    }
    assert!(figure.is_some(), "he names his number once he's said the rest");
    // What he named is on the table: a yes to it is an offer of it.
    let v = say(&mut g, &f, sid, "Okay, we'll do that.", ear(vec![act("answer", "accept", "", "")], vec![]));
    let c = v["confirm"].as_array().and_then(|c| c.first()).cloned();
    assert!(c.is_some_and(|c| c["text"].as_str().is_some_and(|x| x.contains("a year"))), "a yes to what he named: {v}");
    assert!(trust(&g, sid) >= before - 1e-6, "asking again and stopping short cost no trust");
    // End the talk short of his number: warmly.
    ok(&mut g, "talk_wrap", json!({ "id": sid }));
    let s = scene_of(&g, sid);
    assert!(s.outcome.iter().any(|x| x.starts_with("He's grateful")), "{:?}", s.outcome);
    assert!(trust(&g, sid) >= before - 1e-6);
}

/// A raise while his family decides replaces the first number and keeps
/// their day; a rival who moves before it is a call to you.
#[test]
fn a_raise_replaces_the_first_number_and_a_rivals_move_is_a_call() {
    let (mut w, mine) = world();
    let found = candidates(&mut w, mine, Some(Decider::Parent));
    let Some(&(i, n)) = found.first() else {
        println!("no parent-decided senior money can win in this world");
        return;
    };
    let id = w.people[i].player.id;
    let him = Them::Player(id);
    let (mut g, f, sid) = talk_with(w, mine, i, Kind::HomeVisit, "nego-raise");
    let first = (n.lead + 0.2 * (n.commit - n.lead)).round();
    let v = say(&mut g, &f, sid, "Here's our offer.", ear(vec![offer_act(first)], vec![]));
    let c = v["confirm"].as_array().and_then(|c| c.first()).cloned().expect("left with his family");
    ok(&mut g, c["cmd"].as_str().unwrap(), c["args"].clone());
    let by = g.world.as_ref().unwrap().folk.live.persona.owed.iter().find(|o| o.with == him).expect("owed").by;
    let second = (n.lead + 0.5 * (n.commit - n.lead)).round();
    let v = say(&mut g, &f, sid, "Let me raise that.", ear(vec![offer_act(second)], vec![]));
    let c = v["confirm"].as_array().and_then(|c| c.first()).cloned().expect("the raise waits on your confirm");
    assert!(c["stand"]["replaces"].as_str().is_some(), "the card says it replaces the first: {c}");
    // Before you confirm, the first offer is still with them.
    assert_eq!(g.world.as_ref().unwrap().folk.live.persona.owed.iter().filter(|o| o.with == him).count(), 1);
    let r = ok(&mut g, c["cmd"].as_str().unwrap(), c["args"].clone());
    assert!(r.to_string().contains("replaces"), "{r}");
    {
        let w = g.world.as_ref().unwrap();
        let owed: Vec<_> = w.folk.live.persona.owed.iter().filter(|o| o.with == him).collect();
        assert_eq!(owed.len(), 1, "one offer with them");
        assert!(owed[0].offer.gives.contains(&Give::Money(second)), "{:?}", owed[0].offer);
        assert!(owed[0].by <= by, "the raise keeps their day");
    }
    // A stronger school offers him before their answer: a call to you.
    {
        let w = g.world.as_mut().unwrap();
        let strong = (0..w.programs.len())
            .filter(|&k| k != mine && w.programs[k].division == Division::FBS && !w.people[i].cal.offers.contains(&k))
            .max_by(|a, b| {
                afm_engine::world::front_office::college::appeal_of(w, i, *a)
                    .same_cmp(&afm_engine::world::front_office::college::appeal_of(w, i, *b))
            })
            .unwrap();
        w.people[i].cal.offers.push(strong);
        let d = w.today.add(1);
        w.today = d;
        recruit::day(w, d);
        let heard =
            w.calendar.events.values().flatten().any(|e| e.rule == "A rival moved on a recruit you're waiting on");
        let owed = w.folk.live.persona.owed.iter().find(|o| o.with == him);
        assert!(heard || owed.is_none_or(|o| !o.warned), "a rival's move is a call");
        let _ = owed;
    }
}

/// A bare "commit" with no offer out lists what he'd need, your offer
/// first, in place of a flat no.
#[test]
fn a_bare_commit_with_no_offer_lists_what_he_needs() {
    let (mut w, mine) = world();
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let id = w.people[i].player.id;
    fc::add(&mut w, id).unwrap();
    let (g, _f, sid) = talk_with(w, mine, i, Kind::RecruitCall, "nego-bare");
    let w = g.world.as_ref().unwrap();
    let (wl, words) = recruit::willing(w, &scene_of(&g, sid), &Request::Commit).expect("the desk answers commit");
    assert_eq!(wl, Willing::No);
    assert!(words.starts_with("He'd need your offer before he could commit."), "{words}");
    assert!(words.len() > "He'd need your offer before he could commit.".len(), "and what else: {words}");
}

/// Recruit `i`'s brother as the world keeps one (`ties::Kind::Family`): a
/// younger kid in the world's high schools, good enough for an offer at
/// your level (three stars). His id.
fn brother_of(w: &mut World, i: usize) -> u32 {
    use afm_engine::world::folk::ties::{Kind as TieKind, Tie, Ties};
    let year = w.people[i].class_of;
    if !w.people.iter().any(|p| p.stage == Stage::HighSchool && p.class_of == year + 1) {
        w.add_class_aged(16);
    }
    let k = (0..w.people.len())
        .find(|&k| k != i && w.people[k].stage == Stage::HighSchool && w.people[k].class_of == year + 1)
        .expect("a junior");
    w.people[k].stars = 3;
    w.people[k].camp_stars = 3;
    let (a, b) = (w.people[i].player.id, w.people[k].player.id);
    let mut list = w.folk.ties.list.clone();
    list.push(Tie {
        a,
        b,
        kind: TieKind::Family,
        strength: 90,
        since: w.year as i16,
        together: false,
        at: afm_engine::world::folk::ties::NOWHERE,
    });
    let mut ties = Ties::default();
    ties.list = list;
    ties.drawn = w.folk.ties.drawn;
    w.folk.ties = ties;
    b
}

/// Gap 2: a kid with a brother good enough for your offer names the
/// brother's offer in what would get him there, before money, so he asks
/// for less money with it; a yes to it puts the brother's offer on the
/// table and your confirm offers him.
#[test]
fn a_brothers_offer_is_on_his_path_before_money() {
    let (mut w, mine) = world();
    let mut found = candidates(&mut w, mine, Some(Decider::Himself));
    // A senior who wants money for his yes before one who'd lead for none.
    found.sort_by_key(|x| x.1.lead <= 0.0);
    // Each senior with a brother: the brother's offer is on his path, or
    // the figure he'd name anyway already covers it (then he doesn't ask).
    let mut on_path = None;
    for &(i, n) in &found {
        let him = Them::Player(w.people[i].player.id);
        let short = money(n.lead);
        let before = deals::commit_path(&w, him, &short).expect("a path");
        assert_eq!(before.family, None, "no brother, no family offer");
        let b = brother_of(&mut w, i);
        assert_eq!(deals::family_to_offer(&w, i, mine), Some(b), "his brother is good enough for your offer");
        let after = deals::commit_path(&w, him, &short).expect("a path");
        if let (Some(x), Some(y)) = (after.money, before.money) {
            assert!(x <= y, "with his brother's offer he needs no more money: {x} {y}");
        }
        assert!(after.family.is_none() || after.family == Some(b), "{after:?}");
        if after.family == Some(b) {
            on_path = Some((i, n, b));
            break;
        }
    }
    println!("seniors weighed: {}", found.len());
    let Some((i, n, b)) = on_path else {
        panic!("a senior whose brother's offer is on his path, of {}", found.len());
    };
    // On the talk: he names his brother, and a yes to it offers him.
    let name = {
        let k = afm_engine::world::folk::person(&w, b).unwrap();
        w.people[k].name.clone()
    };
    let (mut g, f, sid) = talk_with(w, mine, i, Kind::RecruitCall, "nego-brother");
    say(&mut g, &f, sid, "Here's our offer.", ear(vec![offer_act(n.lead)], vec![]));
    let mut named = false;
    for _ in 0..3 {
        say(&mut g, &f, sid, "So will you commit?", ear(vec![act("request", "commit", "", "")], vec![]));
        if voice_card(&f).contains(&name) {
            named = true;
            break;
        }
    }
    assert!(named, "he names his brother: {}", voice_card(&f));
    let v = say(&mut g, &f, sid, "Okay, we'll do that.", ear(vec![act("answer", "accept", "", "")], vec![]));
    let c = v["confirm"].as_array().and_then(|c| c.first()).cloned().expect("a yes to what he named");
    ok(&mut g, c["cmd"].as_str().unwrap(), c["args"].clone());
    let w = g.world.as_ref().unwrap();
    // The money he had just said he'd take is in it, never forgotten (an
    // offer of nothing a year holds no money).
    let held = recruit::standing_offer(w, &recruit::with(w, &scene_of(&g, sid)).expect("his talk"));
    let paid = held.gives.iter().find_map(|x| if let Give::Money(m) = x { Some(*m) } else { None });
    assert!(paid.unwrap_or(0.0) >= n.lead, "your yes keeps the {} he'd take: {held:?}", n.lead);
    let k = afm_engine::world::folk::person(w, b).unwrap();
    assert!(w.people[k].cal.offers.contains(&mine), "your confirm offered his brother: {c}");
}

/// Gap 3: his number past what's left in your NIL budget is named as his,
/// marked past it, said plainly in your staff's note and never put on the
/// table as his counter.
#[test]
fn a_number_past_your_budget_is_named_but_not_on_the_table() {
    let (mut w, mine) = world();
    let found = candidates(&mut w, mine, Some(Decider::Himself));
    let Some(&(i, n)) = found.first() else {
        println!("no senior who decides himself money can win in this world");
        return;
    };
    let id = w.people[i].player.id;
    let him = Them::Player(id);
    // Leave about a quarter of his number in your budget.
    let target = 0.25 * n.commit;
    for _ in 0..4 {
        let over = fc::budget(&w, mine).left - target;
        let c = &mut w.programs[mine].collective;
        c.budget = (c.budget - over).max(0.0);
        if c.school > 0.0 {
            c.school = (c.school - over).max(0.0);
        }
    }
    let room = fc::money_room(&w, id).expect("a budget");
    assert!(room < 0.5 * n.commit, "room {room} against {n:?}");
    let path = deals::commit_path(&w, him, &Offer::default()).expect("a path");
    assert!(path.past_budget, "{path:?}");
    assert!(path.money.is_some_and(|m| m > room), "his number is his own: {path:?}");
    let (mut g, f, sid) = talk_with(w, mine, i, Kind::RecruitCall, "nego-budget");
    let mut noted = false;
    for _ in 0..3 {
        let v = say(&mut g, &f, sid, "So will you commit?", ear(vec![act("request", "commit", "", "")], vec![]));
        if v.to_string().contains("past the") {
            noted = true;
            break;
        }
    }
    assert!(noted, "your staff says it's past your budget");
    let v = say(&mut g, &f, sid, "Okay, we'll do that.", ear(vec![act("answer", "accept", "", "")], vec![]));
    let money_on = v["confirm"].as_array().is_some_and(|c| c.iter().any(|c| c["text"].to_string().contains("a year")));
    assert!(!money_on, "no figure you can't pay goes on the table: {v}");
}
