//! Leverage for recruits, transfers and their families (lanes LV3 and
//! LV4, `docs/design/leverage.md`, "Recruits and transfers" and
//! "Parents"). An unranked quarterback with no offers, called by the
//! biggest program there is, reads a weak hand: he wants the offer, hears
//! a hard truth on his game as fair, and doesn't haggle over money. A
//! five-star holding bigger offers than yours reads a strong one. His
//! parents read their son's hand in their own words, with who in the
//! family decides; so do the parents of a player of yours.

use afm_engine::world::background::Decider;
use afm_engine::world::data::Division;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::ear::{Hit, How, Item};
use afm_engine::world::folk::persona::makeup;
use afm_engine::world::folk::persona::talk::leverage::{self, Decides, Hand, Respect, recruit};
use afm_engine::world::folk::scene::Kind;
use afm_engine::world::folk::{self, Team};
use afm_engine::world::{Visit, World};

use super::recruit_tests::{recruit_talk, unoffered_qb};
use super::tests::{game, scene_of, talk};

fn card(w: &World, l: &leverage::Leverage) -> String {
    l.card(&makeup::makeup(w, l.him)).join(" | ")
}

fn him_of(g: &crate::Game, sid: u32) -> u32 {
    scene_of(g, sid).a as u32
}

#[test]
fn an_unranked_quarterback_with_no_offers_reads_a_weak_hand() {
    let (mut g, sid) = unoffered_qb("lv3-qb");
    let id = him_of(&g, sid);
    {
        let w = g.world.as_mut().unwrap();
        let i = folk::person(w, id).unwrap();
        w.people[i].stars = 0;
    }
    let w = g.world.as_ref().unwrap();
    let them = Them::Player(id);
    let s = scene_of(&g, sid);
    let l = leverage::read(w, Some(&s), them).expect("a recruit has a read");
    assert!(recruit::is(&l));
    assert_eq!(l.decides, Decides::You, "your offer is yours to make");
    assert!(l.on_the_line, "the offer is what the call is about");
    assert_eq!(l.case, Hand::Weak, "{:?}", l.factors);
    assert_eq!(l.hand, Hand::Weak, "{:?}", l.factors);
    let c = card(w, &l);
    assert!(c.contains("What rides on this for you: an offer from his program, and he decides it"), "{c}");
    assert!(c.contains("Where you stand as a recruit: the services haven't ranked you"), "{c}");
    assert!(c.contains("no other school has offered you"), "{c}");
    assert!(c.contains("You don't hold the cards here: you want his offer"), "{c}");
    assert!(c.contains("you hear his read on your game out even where you see it differently"), "{c}");

    // A hard truth on his game is fair: his own standing backs it. A
    // question stays a question, and an insult is never fair.
    let wants = super::parts_of(s.kind).wanting.wants(w, them);
    let truth = Hit { on: them, item: Item::Pride, how: How::Stung };
    assert_eq!(leverage::judge(Some(&l), &wants, &truth).how, How::Pressed);
    let doubt = Hit { on: them, item: Item::Pride, how: How::Doubted };
    assert_eq!(leverage::judge(Some(&l), &wants, &doubt).how, How::Doubted);
    let insult = Hit { on: them, item: Item::Pride, how: How::Insulted };
    assert_eq!(leverage::judge(Some(&l), &wants, &insult).how, How::Insulted);

    // A kid nobody has offered doesn't haggle over money with the school
    // he wants an offer from.
    assert_eq!(leverage::money_share(w, them), leverage::WANTS_WEAK);
    // He respects the head coach the way the college game does.
    assert_eq!(leverage::respect(w, them), Respect::Deep);
}

#[test]
fn a_five_star_with_bigger_offers_reads_a_strong_hand() {
    let (mut g, _, sid, i, id, mine) = recruit_talk("lv3-star", Kind::RecruitCall, Decider::Himself);
    {
        let w = g.world.as_mut().unwrap();
        w.people[i].stars = 5;
        let you = w.programs[mine].prestige;
        let bigger: Vec<usize> =
            (0..w.programs.len()).filter(|&k| k != mine && w.programs[k].division == Division::FBS).take(4).collect();
        for &k in &bigger {
            w.programs[k].prestige = (you + 0.2).min(1.0).max(w.programs[k].prestige);
        }
        w.programs[mine].prestige = (w.programs[mine].prestige).min(0.75);
        w.people[i].cal.offers.extend(bigger.iter().copied());
        let day = w.today.add(-10);
        w.people[i].cal.visits.push((bigger[0], day, Visit::Official));
    }
    let w = g.world.as_ref().unwrap();
    let them = Them::Player(id);
    let l = leverage::read(w, Some(&scene_of(&g, sid)), them).expect("a recruit has a read");
    assert_eq!(l.decides, Decides::Him, "your offer is out: where he goes is his to decide");
    assert!(!l.on_the_line);
    assert_eq!(l.case, Hand::Strong, "{:?}", l.factors);
    assert_eq!(l.hand, Hand::Strong, "{:?}", l.factors);
    let c = card(w, &l);
    assert!(c.contains("you're a five-star"), "{c}");
    assert!(c.contains("is a step above his program"), "{c}");
    assert!(c.contains("you've taken official visits to"), "{c}");
    assert!(c.contains("Schools are lining up for you"), "{c}");
    // A hard truth on a five-star's game isn't backed by his standing.
    let wants = super::parts_of(Kind::RecruitCall).wanting.wants(w, them);
    let truth = Hit { on: them, item: Item::Pride, how: How::Stung };
    assert_eq!(leverage::judge(Some(&l), &wants, &truth).how, How::Stung);
    assert_eq!(leverage::money_share(w, them), 1.0, "nothing of his is on the line");
}

#[test]
fn his_parents_read_their_sons_hand_in_their_own_words() {
    let (g, _, sid, i, id, _) = recruit_talk("lv4-parents", Kind::HomeVisit, Decider::Parent);
    let w = g.world.as_ref().unwrap();
    let first = w.people[i].name.split_whitespace().next().unwrap().to_string();
    let s = scene_of(&g, sid);
    let son = leverage::read(w, Some(&s), Them::Player(id)).expect("the son's read");
    let decider = Them::Kin(id, 0);
    let l = leverage::read(w, Some(&s), decider).expect("his family has a read");
    assert!(recruit::is_family(&l));
    assert_eq!(l.decides, son.decides);
    assert_eq!(l.on_the_line, son.on_the_line);
    let c = card(w, &l);
    assert!(c.contains(&format!("What rides on this for your family: where {first} plays college football")), "{c}");
    assert!(c.contains("you have the last word"), "{c}");
    assert!(c.contains("Where your son stands, as the family knows it: "), "{c}");
    assert!(c.contains(&format!("{first} ")), "{c}");
    assert!(!c.contains("you're a "), "their son's words, not his own: {c}");
    // The other parent has a say, not the last word.
    let other = leverage::read(w, Some(&s), Them::Kin(id, 1)).expect("the other parent's read");
    assert!(card(w, &other).contains("someone else in the family has the last word"), "{}", card(w, &other));
    assert_eq!(leverage::respect(w, decider), Respect::Deep);
}

#[test]
fn a_parent_of_your_player_reads_his_sons_place() {
    let (mut g, _, him) = game("lv4-player", false);
    let sid = talk(&mut g, him, "role");
    let w = g.world.as_ref().unwrap();
    assert!(matches!(Team::seat(w), Some(Team::College(_))));
    let first = w.people[folk::person(w, him).unwrap()].name.split_whitespace().next().unwrap().to_string();
    let son = leverage::read(w, Some(&scene_of(&g, sid)), Them::Player(him)).expect("a player of yours");
    let l = leverage::read(w, None, Them::Kin(him, 0)).expect("his family has a read");
    let c = card(w, &l);
    assert!(
        c.contains(&format!("What rides on this for your family: {first}'s place and his future on his team")),
        "{c}"
    );
    assert!(c.contains("You ") || c.contains("you "), "{c}");
    assert!(!recruit::is(&son), "a player of yours keeps his own stance");
}
