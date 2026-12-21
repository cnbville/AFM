//! Who leads a talk (talk direction lane TD1, items 3 to 5, agreed by Cain
//! 2026-12-10): an interview opens with you; a player you called in about
//! a rule break waits for you in a talk you can type in, and says what he
//! came in ready to say on his first answer (on the chips alone he speaks
//! as it opens, since the chips answer him); the read gives the boss his
//! own meeting and a candidate less of the power; and what he calls you
//! comes from who you are to him, never your first name from a player or
//! "Coach" from your boss. On the tiny seat worlds, so the quick check
//! runs it.

use super::legacy::seat;
use crate::player::{PlayingTime, Trait};
use crate::world::coach::{Group, Role};
use crate::world::folk::cast::{self, CastRef};
use crate::world::folk::persona::office;
use crate::world::folk::persona::room::{Channel, Place, Present, Room, Seat};
use crate::world::folk::persona::speech::{self, Call};
use crate::world::folk::persona::talk::lead::{self, Asked, Leads, Power};
use crate::world::folk::persona::talk::leverage::{self, Hand};
use crate::world::folk::persona::{Them, makeup};
use crate::world::folk::rules::{RuleKind, Violation};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::{Team, staffing};
use crate::world::{Stage, World};

/// Your college program with one level-headed sophomore backup on it.
fn one_man() -> (World, usize) {
    nth_man(0)
}

/// As `one_man`, from the nth high schooler of the class.
fn nth_man(n: usize) -> (World, usize) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let i = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).nth(n).unwrap();
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(p);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.last_role = Some(PlayingTime::Backup);
    q.trust = 0.5;
    q.mood = 0.0;
    q.bg.stability = 10.0;
    for t in Trait::ALL {
        q.player.personality.traits.set(t, 10.0);
    }
    w.programs[p].roster.push(i);
    (w, i)
}

/// A curfew break waiting on you, opened.
fn rule_break(w: &mut World, i: usize) -> Scene {
    let who = w.people[i].player.id;
    let mut s = Scene::new(Kind::Discipline, w.today, "A break");
    s.a = who as u64;
    s.b = RuleKind::ALL.iter().position(|x| *x == RuleKind::Curfew).unwrap() as u64;
    s.stops = false;
    s.team = Team::seat(w);
    let sid = scene::add(w, s);
    w.folk.cases.push(Violation { id: who, kind: RuleKind::Curfew, date: w.today, scene: sid, prior: 0 });
    scene::open(w, sid).unwrap()
}

/// A coach who isn't on your staff.
fn outsider(w: &World) -> usize {
    let team = Team::seat(w).unwrap();
    (0..w.coaches.len())
        .find(|&c| w.coaches[c].job.is_none_or(|j| Team::from_employer(j.employer) != team))
        .expect("a coach elsewhere")
}

fn across(who: Them, place: Place) -> Room {
    Room { channel: Channel::InPerson(place), present: vec![Present { who, seat: Seat::Across, speaks: false }] }
}

#[test]
fn an_interview_opens_with_you() {
    let mut w = seat("college");
    let c = outsider(&w);
    let id = staffing::start_interview(&mut w, c, Role::OffensiveCoordinator).unwrap();
    let s = scene::open(&mut w, id).unwrap();
    assert!(s.lines.iter().all(|l| l.by == 0), "he says nothing before your first question: {:?}", s.lines);
    assert!(
        s.lines.iter().any(|l| l.text.contains("binder he made for the offensive coordinator job")),
        "{:?}",
        s.lines
    );
    assert!(s.picks.iter().any(|p| p.code == 60), "the questions are yours to ask");
    // You lead it, and he has less of the power than you.
    let l = lead::read(&w, &s, &across(Them::Coach(c), Place::Office), Them::Coach(c)).expect("a read");
    assert_eq!((l.asked, l.leads), (Asked::You, Leads::You));
    assert_ne!(l.power, Power::More, "a candidate never holds more of the power than the head coach hiring");
    let card = l.card().join(" | ");
    assert!(card.contains("He's interviewing you, so this talk is his to lead"), "{card}");
}

#[test]
fn a_man_you_called_in_waits_for_you_in_a_typed_talk() {
    // Cain's discipline meeting: the player he called in spoke first.
    let (mut w, i) = one_man();
    w.typed_talks = true;
    let s = rule_break(&mut w, i);
    assert!(s.lines.iter().all(|l| l.by != 2), "he waits for you: {:?}", s.lines);
    assert_eq!(s.held.len(), 1, "what he came in ready to say is held: {:?}", s.held);
    assert!(!s.held[0].text.is_empty());
    let words = lead::held_words(&s.held);
    assert!(words[0].starts_with("what you came in ready to say"), "{words:?}");
    // A chip answered before any typed line: his words come first, as they
    // would with no typed lines.
    let held = s.held[0].text.clone();
    let n = s.lines.len();
    let after = scene::answer(&mut w, s.id, 500).unwrap();
    let k = after.lines.iter().position(|l| l.by == 2 && l.text == held).expect("his words are said");
    assert_eq!(k, n, "his words first, before your ruling: {:?}", after.lines);
    assert!(after.lines.len() > n + 1, "then your ruling: {:?}", after.lines);
    assert!(after.held.is_empty());
}

#[test]
fn on_the_chips_alone_he_says_his_piece_as_it_opens() {
    let (mut w, i) = one_man();
    assert!(!w.typed_talks);
    let s = rule_break(&mut w, i);
    assert!(s.lines.iter().any(|l| l.by == 2), "the chips answer what he said: {:?}", s.lines);
    assert!(s.held.is_empty());
}

#[test]
fn the_boss_leads_his_own_meeting() {
    let w = seat("college");
    let team = Team::seat(&w).unwrap();
    let boss = office::cast_them(&w, CastRef::new(team, cast::boss_role(team), 0));
    assert_eq!(makeup::kind(&w, boss), crate::world::folk::persona::wants::Kind::Boss);
    let mut s = Scene::new(Kind::BossMeeting, w.today, "Your goals for the season");
    s.team = Some(team);
    let l = lead::read(&w, &s, &across(boss, Place::Office), boss).expect("a read");
    assert_eq!((l.asked, l.leads), (Asked::Him, Leads::Him));
    assert_ne!(l.power, Power::Less, "your boss never has less of the power than you");
    assert!(l.over_you(), "his meeting is his to run, whatever his hand: {l:?}");
    let card = l.card().join(" | ");
    assert!(card.contains("You asked for this meeting"), "{card}");
}

#[test]
fn a_man_with_less_power_keeps_his_edge() {
    // A player with no strong hand: the first of the class who, set up as
    // `one_man` sets him, holds none (his hand reads his body and play, so
    // which boy that is follows the generator).
    let talk = |w: &World, i: usize| {
        let mut s = Scene::new(Kind::OneOnOne, w.today, "A talk");
        s.a = w.people[i].player.id as u64;
        s
    };
    let (w, i) = (0..40)
        .map(nth_man)
        .find(|(w, i)| {
            let him = Them::Player(w.people[*i].player.id);
            leverage::read(w, Some(&talk(w, *i)), him).is_some_and(|l| l.hand != Hand::Strong)
        })
        .expect("a man with no strong hand");
    let him = Them::Player(w.people[i].player.id);
    let s = talk(&w, i);
    let l = lead::read(&w, &s, &across(him, Place::Office), him).expect("a read");
    assert_eq!(l.power, Power::Less, "your player, with no strong hand");
    let card = l.card().join(" | ");
    assert!(card.contains("you ask rather than tell"), "{card}");
    assert!(card.contains("your ambition and your edge still come through"), "never a polite diplomat: {card}");
    // At his own home the welcome and his family are his.
    let home = lead::read(&w, &s, &across(him, Place::Home), him).expect("a read");
    assert!(home.his_part.iter().any(|x| x.contains("It's your home")), "{:?}", home.his_part);
}

#[test]
fn what_he_calls_you_comes_from_who_you_are_to_him() {
    let (mut w, _) = one_man();
    let p = w.seat.and_then(|s| s.program).unwrap();
    // Every man on the roster: "Coach", "Coach" and your name, sir or
    // nothing, never your first name.
    let you = "Cain Hale";
    let men: Vec<u32> = w.programs[p].roster.iter().map(|&i| w.people[i].player.id).collect();
    assert!(!men.is_empty());
    for id in &men {
        let him = Them::Player(*id);
        assert_eq!(speech::call(&w, him, makeup::kind(&w, him)), Call::Title);
        let h = speech::habits(&w, him, you);
        assert!(!h[0].contains("first name, \"Cain\""), "{h:?}");
        assert!(!h[0].contains("Cain\""), "{h:?}");
    }
    // Your boss: your first name or nothing, never "Coach".
    let team = Team::seat(&w).unwrap();
    let boss = office::cast_them(&w, CastRef::new(team, cast::boss_role(team), 0));
    assert_eq!(speech::call(&w, boss, makeup::kind(&w, boss)), Call::First);
    let h = speech::habits(&w, boss, you);
    assert!(!h[0].contains("you call the coach \"Coach"), "{h:?}");
    // A coach up for a job on your staff says "Coach", never your name.
    let c = outsider(&w);
    staffing::start_interview(&mut w, c, Role::PositionCoach(Group::Receivers)).unwrap();
    assert_eq!(speech::call(&w, Them::Coach(c), makeup::kind(&w, Them::Coach(c))), Call::Title);
}

#[test]
fn he_rests_the_title_for_two_lines_after_he_uses_it() {
    let you = "Cain Hale";
    assert!(speech::addressed(&["Fair enough, Coach."], you));
    assert!(speech::addressed(&["Yes sir, I hear you."], you));
    assert!(speech::addressed(&["Fair enough, Cain."], you));
    assert!(speech::addressed(&["I'll be there.", "Ma'am, that's fair."], you));
    assert!(!speech::addressed(&["Fair enough.", "My coaching is the best part of me."], you));
    assert!(!speech::addressed(&[], you));
    // The rest takes the place of what he calls you, so the card never
    // says both.
    let mut habits =
        vec!["you call the coach \"Coach\", but only now and then".to_string(), "you say less".to_string()];
    speech::rest(&mut habits);
    assert_eq!(habits, vec![speech::REST.to_string(), "you say less".to_string()]);
}

#[test]
fn a_rules_matter_is_theirs_to_lead() {
    // Infractions lane IF6's meetings: your director of compliance brings
    // you a break, the NCAA's investigator interviews you. They asked for
    // it, so it's theirs to lead, and closeness doesn't share a rules
    // matter's lead.
    use crate::world::folk::persona::wants::Kind as WhoKind;
    use crate::world::infractions::yours;
    let w = seat("college");
    let team = Team::seat(&w).unwrap();
    let director = Them::Drawn(WhoKind::Compliance, office::rules::key(team));
    let investigator = yours::investigator(0);
    assert!(lead::FORMAL.contains(&Kind::Compliance));
    for (who, b, words) in [
        (director, yours::BRING, "You asked for this meeting"),
        (investigator, yours::INTERVIEW, "You're interviewing him"),
    ] {
        let mut s = Scene::new(Kind::Compliance, w.today, "A compliance matter");
        s.b = b;
        let l = lead::read(&w, &s, &across(who, Place::Office), who).expect("a read");
        assert_eq!((l.asked, l.leads), (Asked::Him, Leads::Him));
        let card = l.card().join(" | ");
        assert!(card.contains(words), "{card}");
    }
}
