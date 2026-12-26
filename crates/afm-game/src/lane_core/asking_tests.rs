//! Who asks for you, and why (screen gaps 12-22, gap 8): a family's call
//! that rang is a row with who he is and whether Continue holds for it,
//! the small ones go to your staff in one press, and the urgent one is
//! "Now" only while it rings.

use afm_engine::world::data::Division;
use afm_engine::world::folk::scene::{self, Kind, Scene, Who};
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

fn call(w: &mut World, i: usize, pi: usize, stops: bool) -> u32 {
    let id = w.people[i].player.id;
    let mut s = Scene::new(Kind::FamilyCall, w.today, format!("{}'s mother called", w.people[i].name));
    s.stops = stops;
    s.place = "A call from his mother".into();
    s.a = id as u64;
    s.b = pi as u64;
    s.who = vec![Who::Player(id), Who::Group("His mother".into())];
    scene::add(w, s)
}

#[test]
fn a_familys_call_says_who_he_is_and_the_small_ones_go_in_one_press() {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let job = Job::College(w.programs.iter().position(|p| p.division == Division::FBS).unwrap());
    w.start_career(&you(), job, 7);
    let pi = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(17);
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(2).collect();
    let (small, big) = (kids[0], kids[1]);
    w.people[small].stars = 3;
    w.people[small].cal.commit = None;
    w.people[big].stars = 5;
    let quiet = call(&mut w, small, pi, false);
    let loud = call(&mut w, big, pi, true);
    let page = super::page(&w, &json!({}));
    let items = page["items"].as_array().unwrap();
    let row = |sid: u32| items.iter().find(|r| r["id"] == format!("s{sid}")).unwrap_or_else(|| panic!("{page}"));
    let (q, l) = (row(quiet), row(loud));
    assert!(q["who"].as_str().unwrap().starts_with("Three-star"), "{q}");
    assert!(l["who"].as_str().unwrap().starts_with("Five-star"), "{l}");
    assert_eq!(q["tag"], "Waiting", "a memo to call back: Continue doesn't hold for it");
    let rings = scene::waiting(&w).iter().any(|s| s.id == loud);
    assert_eq!(l["tag"] == "Now", rings, "Now only while it rings: {l}");
    assert_eq!(q["small"], true);
    assert_eq!(l["small"], false, "a five-star's call isn't small");
    // The five-star first: he matters most.
    let at = |sid: u32| items.iter().position(|r| r["id"] == format!("s{sid}")).unwrap();
    assert!(at(loud) < at(quiet), "{page}");
    assert_eq!(super::count(&w), items.len());
    // The card says what happens if your staff takes it.
    let card = super::page(&w, &json!({ "open": format!("s{quiet}") }));
    let know = card["stops"]["know"].as_array().unwrap();
    assert!(
        know.iter().any(|k| k["head"] == "If your staff takes it" && !k["text"].as_str().unwrap().is_empty()),
        "{card}"
    );
    // One press: the small one goes to your staff, the five-star stays.
    assert!(page["hand"].is_object(), "{page}");
    assert!(crate::big::gate(Some(&w), "talk_asking_hand", &json!({})).is_some(), "it asks first");
    super::hand_small(&mut w).unwrap();
    let s = w.folk.scenes.iter().find(|s| s.id == quiet).unwrap();
    assert!(s.done && s.handed.is_some(), "handed on");
    assert!(!w.folk.scenes.iter().find(|s| s.id == loud).unwrap().done, "the big one waits for you");
    assert_eq!(super::count(&w), items.len() - 1);
}

/// A pro's pay is his agent's to bring to you (Cain 2026-12-25): the row
/// is the agent's, the card carries the numbers and your people's view,
/// and "Not now" answers it with his deal untouched.
#[test]
fn an_agent_asks_about_his_clients_pay_and_you_decide() {
    use afm_engine::player::Trait;
    use afm_engine::world::pro::money;
    let (mut g, _, t, id) = crate::live_talk::persona::calls::tests::game("asking-pay", false);
    let i = {
        let w = g.world.as_mut().unwrap();
        let year = w.year;
        let i = afm_engine::world::folk::person(w, id).unwrap();
        w.people[i].player.personality.traits.set(Trait::Greed, 18.0);
        let c = w.people[i].pro.as_mut().unwrap();
        c.contract = Some(money::build(t, money::Kind::Veteran, year - 2, &money::Terms::flat(3, 1.0e6)));
        i
    };
    let w = g.world.as_ref().unwrap();
    let key = format!("p{id}");
    let page = super::page(w, &json!({ "open": key }));
    let row = page["items"].as_array().unwrap().iter().find(|r| r["id"] == key).unwrap_or_else(|| panic!("{page}"));
    assert_ne!(row["name"], w.people[i].name, "the agent asks, not his client: {row}");
    assert!(row["text"].as_str().unwrap().contains("front office"), "{row}");
    let card = &page["stops"];
    let heads: Vec<&str> = card["know"].as_array().unwrap().iter().filter_map(|k| k["head"].as_str()).collect();
    assert!(heads.contains(&"The numbers") && heads.contains(&"Your people's view"), "{card}");
    let options = card["options"].as_array().unwrap();
    assert!(options.iter().any(|o| o["go"] == "fo_talk"), "{card}");
    assert!(!options.iter().any(|o| o["cmd"] == "people_talk"), "{card}");
    let signed = |w: &World| w.people[i].pro.as_ref().unwrap().contract.as_ref().map(|k| (k.signed, k.apy()));
    let was = signed(w);
    let wait = options.iter().find(|o| o["cmd"] == "people_pay_wait").expect("not now");
    g.call("people_pay_wait", &wait["args"]).unwrap();
    let w = g.world.as_ref().unwrap();
    let page = super::page(w, &json!({}));
    assert!(!page["items"].as_array().unwrap().iter().any(|r| r["id"] == key), "answered: {page}");
    assert_eq!(signed(w), was);
}
