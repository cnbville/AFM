//! Lane N5b on the fake: a call to a pro's agent plays as a v3 talk. His
//! number said back is a yes that waits on your confirm; the confirm signs
//! him through the desk. With no key there is no call.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use afm_ai::Fake;
use afm_ai::fake::body;
use afm_engine::world::folk::persona::negotiate::contract;
use afm_engine::world::front_office::nfl;
use afm_engine::world::pro::{Status, money};
use afm_engine::world::seat::{Job, You};
use afm_engine::world::{World, WorldOptions};
use serde_json::{Value, json};

use super::super::{ear::EAR, voice::VOICE};
use crate::Game;

fn you() -> You {
    serde_json::from_value(json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "ability": afm_engine::world::ten::Ability::all(12.0), "contacts": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 }
    }))
    .unwrap()
}

/// The tiny world with you running an NFL club, and a veteran of yours
/// with an agent whose deal just ran out.
fn world() -> (World, usize, u32) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let t = (0..w.clubs.len())
        .filter(|&t| afm_engine::world::franchise::active_in(&w, t, w.year))
        .max_by_key(|&t| w.clubs[t].roster.len())
        .unwrap();
    w.start_career(&you(), Job::Nfl(t), 7);
    w.today = w.dates.tag_window_open;
    let i = *w.clubs[t]
        .roster
        .iter()
        .filter(|&&i| w.people[i].pro.as_ref().unwrap().status == Status::Roster && contract::has_agent(&w, i))
        .find(|&&i| (4.0e6..15.0e6).contains(&nfl::market_read(&w, i).0))
        .unwrap();
    let year = w.year;
    let c = w.people[i].pro.as_mut().unwrap();
    c.accrued = 5;
    c.contract = Some(money::build(t, money::Kind::Veteran, year - 3, &money::Terms::flat(3, 6.0e6)));
    let id = w.people[i].player.id;
    (w, t, id)
}

pub(crate) fn game(name: &str, fake: bool) -> (Game, Option<Arc<Fake>>, usize, u32) {
    let p: PathBuf = std::env::temp_dir().join(format!("afm-live-n5b-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    let mut g = Game::new(p);
    let (w, t, id) = world();
    g.world = Some(w);
    let f = fake.then(|| {
        let f = Arc::new(Fake::new());
        g.ai.use_fake(f.clone());
        f
    });
    (g, f, t, id)
}

/// Cain's club of 2027-01-02: no pick in the next draft (two gone for a man
/// on the roster), its own first the year after, four the year after that.
pub(crate) fn no_picks(w: &mut World, me: usize) -> (i32, usize) {
    use afm_engine::world::pro::trades::Trade;
    let first = if w.today < w.dates.draft[0].date { w.year } else { w.year + 1 };
    let others: Vec<usize> = (0..w.clubs.len())
        .filter(|&t| t != me && afm_engine::world::franchise::active_in(w, t, w.year))
        .take(2)
        .collect();
    for r in 1..=7 {
        w.market.picks.owner.insert((first, r, me), others[usize::from(r > 2)]);
        if r > 1 {
            w.market.picks.owner.insert((first + 1, r, me), others[1]);
        }
        if r > 4 {
            w.market.picks.owner.insert((first + 2, r, me), others[1]);
        }
    }
    let player = w.people[w.clubs[me].roster[0]].player.id;
    let date = w.today.add(-90);
    let picks = vec![(first, 1, me), (first, 2, me)];
    w.market.picks.trades.push(Trade {
        date,
        buyer: me,
        seller: others[0],
        player,
        picks,
        change: None,
        text: String::new(),
        agreed: None,
        got: Vec::new(),
        men: Vec::new(),
    });
    (first, others[0])
}

/// Cain's sit-down with his general manager (2027-01-02): the picks, where
/// they went and the ways back are on his card from the first line, a line
/// on them is answered from them, the count he hears is true, and nothing on
/// his card or in the ideas calls an NFL club a program.
#[test]
fn the_gm_has_the_clubs_picks_on_his_card() {
    use afm_engine::world::folk::Team;
    use afm_engine::world::folk::scene::{self, Kind, Scene};
    let (mut g, f, t, _) = game("gm-picks", true);
    let f = f.unwrap();
    let w = g.world.as_mut().unwrap();
    let (first, seller) = no_picks(w, t);
    let owner = w.nfl[seller].name;
    let mut s = Scene::new(Kind::Gm, w.today, "Sitting down with the general manager");
    s.team = Team::seat(w);
    s.stops = false;
    let sid = scene::add(w, s);
    let v = ok(&mut g, "people_scene", json!({ "id": sid }));
    let ideas = v["talk"]["ideas"].to_string();
    assert!(ideas.contains("How do we get draft picks back?") && !ideas.contains("program"), "{ideas}");
    let act = json!({ "act": "claim", "topic": "none", "about": "", "claim": "record",
        "value": format!("0 picks in {first}"), "deal": "none", "what": "", "when": "", "words": "", "gives": [], "terms": [] });
    let v = json!({ "acts": [act], "hits": [], "dodged": false, "not_talk": false });
    f.push(EAR, Ok(body(&v.to_string(), 1200, 120)));
    f.push(VOICE, Ok(body(&json!({ "line": "You're right, we have none.", "colour": "" }).to_string(), 900, 60)));
    let text = format!("We have 0 picks in {first}. That's unacceptable");
    let tk = ok(&mut g, "people_say", json!({ "id": sid, "text": text }))["ticket"].as_u64().unwrap();
    let v = finish(&mut g, tk);
    assert_eq!(v["state"], "done", "{v}");
    let asked = f.asked();
    let card = asked.iter().rev().find(|r| r.label == VOICE).expect("the voice was asked");
    let card = format!("{}\n{}", card.history.iter().map(|t| t.text.clone()).collect::<Vec<_>>().join("\n"), card.user);
    assert!(card.contains(&format!("Holds in {first}: no picks at all")), "{card}");
    assert!(card.contains(&format!("went to the {owner}")), "{card}");
    assert!(card.contains("The coach is on the club's draft picks"), "{card}");
    // "The offseason program" is the league's own name for the spring.
    let said =
        card.split("never \"program\" or \"school\" for it").collect::<String>().replace("offseason program", "");
    assert!(!said.contains("program") && !said.contains("the school"), "{said}");
}

fn ok(g: &mut Game, cmd: &str, args: Value) -> Value {
    g.call(cmd, &args).unwrap_or_else(|e| panic!("{cmd}: {e}"))
}

fn finish(g: &mut Game, ticket: u64) -> Value {
    let t = Instant::now();
    loop {
        let v = ok(g, "ai_poll", json!({ "ticket": ticket }));
        if v["state"] != "wait" || t.elapsed() > Duration::from_secs(5) {
            return v;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_call_to_his_agent_signs_him_on_your_confirm() {
    let (mut g, f, t, id) = game("agent", true);
    let f = f.unwrap();
    // His contract page offers the call.
    let page = ok(&mut g, "fo_talk", json!({ "id": id }));
    assert_eq!(page["call"]["cmd"], "talk_agent", "{}", page["call"]);
    let sid = ok(&mut g, "talk_agent", json!({ "id": id }))["scene"].as_u64().unwrap() as u32;
    let scene = ok(&mut g, "people_scene", json!({ "id": sid }));
    assert!(scene.to_string().contains("on the line"), "{scene}");
    let ask = nfl::asking(g.world.as_ref().unwrap(), id).unwrap();
    let gives = vec![
        json!({ "give": "money", "number": ask.apy, "who": "" }),
        json!({ "give": "years", "number": ask.years, "who": "" }),
        json!({ "give": "guaranteed", "number": ask.total() * ask.gtd, "who": "" }),
    ];
    let act = json!({ "act": "offer", "topic": "none", "about": "", "claim": "none", "value": "", "deal": "Contract",
        "what": "", "when": "", "words": "his number", "gives": gives, "terms": [] });
    let v = json!({ "acts": [act], "hits": [], "dodged": false, "not_talk": false });
    f.push(EAR, Ok(body(&v.to_string(), 1200, 120)));
    f.push(VOICE, Ok(body(&json!({ "line": "You have a deal.", "colour": "" }).to_string(), 900, 60)));
    let tk =
        ok(&mut g, "people_say", json!({ "id": sid, "text": "We'll meet your number." }))["ticket"].as_u64().unwrap();
    let v = finish(&mut g, tk);
    assert_eq!(v["state"], "done", "{v}");
    // The ear was told who his client is.
    let asked = f.asked();
    let name = {
        let w = g.world.as_ref().unwrap();
        w.people[afm_engine::world::folk::person(w, id).unwrap()].name.clone()
    };
    assert!(asked.iter().any(|r| r.label == EAR && r.user.contains(&name)), "the client is on the ear's card");
    // Nothing signed before the confirm.
    let w = g.world.as_ref().unwrap();
    let i = afm_engine::world::folk::person(w, id).unwrap();
    assert!(w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap().last_year() < w.year);
    let c = &v["confirm"][0];
    assert!(c["text"].as_str().unwrap().starts_with("Make the offer: "), "{v}");
    ok(&mut g, "talk_confirm", c["args"].clone());
    let w = g.world.as_ref().unwrap();
    let k = w.people[i].pro.as_ref().unwrap().contract.as_ref().unwrap();
    assert!(k.team == t && k.last_year() >= w.year, "signed on the confirm");
}

/// Talk arguments lane WA5: an agent knows who has called on his client, so
/// a fact about the market is one he checks himself: true it is a point, a
/// made-up one he catches. A club's GM knows the calls on his own man, and
/// has only your word for the calls on yours.
#[test]
fn an_agent_and_a_gm_check_who_else_is_calling() {
    use crate::live_talk::persona::talk::weigh_around_tests::{argued, want_tag};
    use crate::live_talk::persona::talk::{n7_tests, room_of};
    use afm_engine::world::folk::claims::check::around;
    use afm_engine::world::folk::claims::{Stated, Truth};
    use afm_engine::world::folk::persona::negotiate::leverage;
    use afm_engine::world::folk::persona::{makeup, wants};
    let mut kept = Vec::new();
    for lie in [false, true] {
        let (mut g, f, t, id) = game(if lie { "wa5-agent-lie" } else { "wa5-agent" }, true);
        let f = f.unwrap();
        let sid = ok(&mut g, "talk_agent", json!({ "id": id }))["scene"].as_u64().unwrap() as u32;
        ok(&mut g, "people_scene", json!({ "id": sid }));
        let n = {
            let w = g.world.as_ref().unwrap();
            leverage::other_bidders(w, afm_engine::world::folk::person(w, id).unwrap()).expect("his market reads")
        };
        let real =
            if n == 0 { "nobody else has called on him".to_string() } else { format!("{n} other clubs want him") };
        let said = if lie { format!("{} other clubs want him", n + 5) } else { real };
        let want = want_tag(&g, sid);
        f.push(
            EAR,
            Ok(body(
                &json!({ "acts": [argued("interest", &said, &want)], "hits": [], "dodged": false, "not_talk": false })
                    .to_string(),
                900,
                60,
            )),
        );
        f.push(VOICE, Ok(body(&json!({ "line": "I know who's called.", "colour": "" }).to_string(), 900, 60)));
        let tk = ok(&mut g, "people_say", json!({ "id": sid, "text": "I know what his market is." }))["ticket"]
            .as_u64()
            .unwrap();
        let v = finish(&mut g, tk);
        assert_eq!(v["state"], "done", "{v}");
        let card = n7_tests::last_cards(&f).1;
        let verdict = if lie { "That isn't so, and you know it" } else { "True, and you know it" };
        assert!(card.contains(verdict), "{card}");
        let w = g.world.as_ref().unwrap();
        let call = w.folk.scenes.iter().find(|s| s.id == sid).unwrap();
        let him = afm_engine::world::folk::persona::talk::across(&room_of(w, call)).expect("his agent");
        kept.push(afm_engine::world::folk::persona::talk::trust_of(w, him));
        if lie {
            continue;
        }
        // The GM: his man's calls he knows, your man's he takes your word on.
        let (club, his) = {
            let club = (0..w.clubs.len())
                .find(|&c| {
                    c != t && afm_engine::world::franchise::active_in(w, c, w.year) && !w.clubs[c].roster.is_empty()
                })
                .unwrap();
            (club, w.people[w.clubs[club].roster[0]].player.id)
        };
        let gid = ok(&mut g, "talk_gm", json!({ "club": club, "id": his }))["scene"].as_u64().unwrap() as u32;
        let w = g.world.as_ref().unwrap();
        let s = w.folk.scenes.iter().find(|s| s.id == gid).unwrap();
        let gm = afm_engine::world::folk::persona::talk::across(&room_of(w, s)).expect("their GM");
        assert_eq!(makeup::kind(w, gm), wants::Kind::Gm, "{gm:?}");
        let calls = |about: u32| {
            let i = afm_engine::world::folk::person(w, about).unwrap();
            let n = leverage::buyers(w, club, i).unwrap();
            let st = Stated {
                kind: "interest".into(),
                about: Some(about),
                value: format!("{} other clubs have called", n + 1),
                ..Default::default()
            };
            around::read(w, s, gm, &st)
        };
        let (own, mine) = (calls(his), calls(id));
        assert_eq!((own.truth, own.knows), (Truth::False, true), "calls on his own man");
        assert_eq!((mine.truth, mine.knows), (Truth::False, false), "calls on yours");
    }
    assert!(kept[1] < kept[0], "a market he knows you made up costs trust: {kept:?}");
}

/// A hard fact is how a table argues ("nobody else has called on him"): the
/// ear hears it sting his client's money, and true, it counts there, where
/// the sting alone only costs. Before, any fact said beside a sting was
/// thrown away.
#[test]
fn a_hard_true_fact_counts_across_the_table() {
    use crate::live_talk::persona::talk::weigh_around_tests::{argued, want_tag};
    use crate::live_talk::persona::talk::{n7_tests, room_of};
    use afm_engine::world::folk::persona::negotiate::leverage;
    let mut kept = Vec::new();
    for fact in [false, true] {
        let (mut g, f, _, id) = game(if fact { "hard-fact" } else { "hard-word" }, true);
        let f = f.unwrap();
        let sid = ok(&mut g, "talk_agent", json!({ "id": id }))["scene"].as_u64().unwrap() as u32;
        ok(&mut g, "people_scene", json!({ "id": sid }));
        let n = {
            let w = g.world.as_ref().unwrap();
            leverage::other_bidders(w, afm_engine::world::folk::person(w, id).unwrap()).expect("his market reads")
        };
        let said =
            if n == 0 { "nobody else has called on him".into() } else { format!("only {n} other clubs want him") };
        let want = want_tag(&g, sid);
        let acts = if fact { vec![argued("interest", &said, &want)] } else { vec![] };
        let read = json!({ "acts": acts, "hits": [{ "on": "", "item": want, "how": "stung" }], "dodged": false,
            "not_talk": false });
        f.push(EAR, Ok(body(&read.to_string(), 900, 60)));
        f.push(VOICE, Ok(body(&json!({ "line": "I know his market.", "colour": "" }).to_string(), 900, 60)));
        let tk = ok(&mut g, "people_say", json!({ "id": sid, "text": "Look at his market." }))["ticket"].as_u64();
        let v = finish(&mut g, tk.unwrap());
        assert_eq!(v["state"], "done", "{v}");
        let card = n7_tests::last_cards(&f).1;
        assert_eq!(card.contains("True, and you know it"), fact, "{card}");
        let w = g.world.as_ref().unwrap();
        let call = w.folk.scenes.iter().find(|s| s.id == sid).unwrap();
        let him = afm_engine::world::folk::persona::talk::across(&room_of(w, call)).expect("his agent");
        kept.push(afm_engine::world::folk::persona::talk::trust_of(w, him));
    }
    assert!(kept[1] > kept[0], "a true hard fact counts for more than the hard word alone: {kept:?}");
}

#[test]
fn with_no_key_there_is_no_call() {
    let (mut g, _, _, id) = game("off", false);
    assert!(g.call("talk_agent", &json!({ "id": id })).is_err());
    let page = ok(&mut g, "fo_talk", json!({ "id": id }));
    assert!(page.get("call").is_none());
}

/// Lane N7's sweep on the calls: a line that begs for every hidden thing,
/// to his agent and to another club's GM, sends cards of words only.
#[test]
fn the_agent_and_gm_calls_send_cards_of_words_only() {
    use crate::live_talk::persona::talk::n7_tests::{BAIT, assert_clean, last_cards, no_hidden_key};
    let (mut g, f, t, id) = game("sweep", true);
    let f = f.unwrap();
    let plain = |f: &Fake| {
        let quiet = json!({ "acts": [], "hits": [], "dodged": false, "not_talk": false });
        f.push(EAR, Ok(body(&quiet.to_string(), 900, 60)));
        f.push(
            VOICE,
            Ok(body(&json!({ "line": "Let's keep this about the deal.", "colour": "" }).to_string(), 600, 40)),
        );
    };
    let sweep = |g: &mut Game, facet: &str, sid: u32| {
        plain(&f);
        let tk = ok(g, "people_say", json!({ "id": sid, "text": BAIT }))["ticket"].as_u64().unwrap();
        let v = finish(g, tk);
        assert_eq!(v["state"], "done", "{facet}: {v}");
        let (e, vc) = last_cards(&f);
        assert_clean(facet, "ear", &e);
        assert_clean(facet, "voice", &vc);
        no_hidden_key(facet, &v, "");
    };
    let sid = ok(&mut g, "talk_agent", json!({ "id": id }))["scene"].as_u64().unwrap() as u32;
    sweep(&mut g, "agent", sid);
    // Another club's GM, about one of his men.
    let (club, his) = {
        let w = g.world.as_ref().unwrap();
        let club = (0..w.clubs.len())
            .find(|&c| c != t && afm_engine::world::franchise::active_in(w, c, w.year) && !w.clubs[c].roster.is_empty())
            .unwrap();
        (club, w.people[w.clubs[club].roster[0]].player.id)
    };
    let sid = ok(&mut g, "talk_gm", json!({ "club": club, "id": his }))["scene"].as_u64().unwrap() as u32;
    sweep(&mut g, "gm", sid);
}

/// A promise of a pick (Cain 2026-11-15): "we'll take you in the first
/// round" is a real promise to a prospect, judged by the draft: kept if
/// your club took him by that round, broken if he was still there at one
/// of your picks by then, void if he was gone before your first chance or
/// never entered the draft.
#[test]
fn a_promise_of_a_pick_is_kept_broken_or_void_by_the_draft() {
    use afm_engine::world::Stage;
    use afm_engine::world::folk::Name;
    use afm_engine::world::folk::persona::{Them, makeup};
    use afm_engine::world::folk::scene::PromiseRead;
    use afm_engine::world::folk::talks::{self, DraftCall, PromiseKind, PromiseTo, draft_call, draft_round};
    use afm_engine::world::pro::ProCareer;
    assert_eq!(
        (draft_round("in the first round"), draft_round("2nd"), draft_round("round 3"), draft_round("")),
        (1, 2, 3, 7)
    );
    let (mut w, t, _) = world();
    assert!(w.today < w.dates.draft[0].date, "the test world sits before the draft");
    // The test world holds only pros: one of another club's men stands in
    // as a college senior.
    let other = (0..w.clubs.len()).find(|&c| c != t && !w.clubs[c].roster.is_empty()).unwrap();
    let prospect = w.clubs[other].roster.pop().unwrap();
    w.people[prospect].stage = Stage::College;
    w.people[prospect].pro = None;
    let id = w.people[prospect].player.id;
    let made = w.today;
    let said = PromiseRead { kind: "draft".into(), condition_words: "1".into(), ..PromiseRead::default() };
    talks::typed_promise(&mut w, 0, id, &said);
    let k = w.folk.promises.len() - 1;
    assert_eq!((w.folk.promises[k].to, w.folk.promises[k].kind), (PromiseTo::Player(id), PromiseKind::Draft(1)));
    let due = w.folk.promises[k].due;
    assert_eq!(due, w.dates.draft[2].date.add(1), "judged the day after the draft");
    // Your first pick is the 20th, in round 1 (a man of yours stands in).
    let year = w.dates.draft[2].date.year();
    let mine = w.clubs[t].roster[0];
    w.people[mine].pro.as_mut().unwrap().draft = Some((year, 1, 20, t));
    let base: ProCareer = (**w.people[mine].pro.as_ref().unwrap()).clone();
    let went = |w: &mut afm_engine::world::World, d: Option<(i32, u32, u32, usize)>, stage: Stage| {
        let mut c = base.clone();
        c.draft = d;
        w.people[prospect].pro = d.map(|_| Box::new(c));
        w.people[prospect].stage = stage;
        draft_call(w, prospect, 1, made)
    };
    assert_eq!(went(&mut w, Some((year, 1, 20, t)), Stage::Pro), DraftCall::Kept);
    assert_eq!(went(&mut w, Some((year, 1, 8, other)), Stage::Pro), DraftCall::Void, "gone before your pick");
    assert_eq!(went(&mut w, Some((year, 1, 25, other)), Stage::Pro), DraftCall::Broken, "you passed on him");
    assert_eq!(went(&mut w, Some((year, 2, 52, t)), Stage::Pro), DraftCall::Broken, "a round later than you said");
    assert_eq!(went(&mut w, None, Stage::Declared), DraftCall::Broken, "undrafted");
    assert_eq!(went(&mut w, None, Stage::College), DraftCall::Void, "he went back to school");
    // Broken, and he went elsewhere: his trust in you and your name with
    // the agents drop; his new club takes no grudge.
    went(&mut w, Some((year, 1, 25, other)), Stage::Pro);
    let key = makeup::key(Them::Player(id));
    let (trust, agents) = (w.folk.mine.trust_of(key).unwrap_or(0.5), w.folk.mine.name(Name::Agents));
    w.today = due;
    talks::check_promises(&mut w, due);
    assert_eq!(w.folk.promises.iter().rev().find(|p| p.to == PromiseTo::Player(id)).unwrap().kept, Some(false));
    assert!(w.folk.mine.trust_of(key).unwrap() < trust, "his trust in you drops");
    assert!(w.folk.mine.name(Name::Agents) < agents, "the agents hear it");
    // After the draft, a pick can't be promised.
    let before = w.folk.promises.len();
    talks::typed_promise(&mut w, 0, id, &said);
    assert_eq!(w.folk.promises.len(), before);
}
