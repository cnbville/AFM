//! Promises in your own words (custom promises lane PW1,
//! `docs/design/custom-promises.md`): a draft becomes parts over the
//! catalogue of facts, the confirm card says how it's judged, a part read
//! every day breaks the day it turns false, a part over his games keeps
//! P1's three in four, a part false the day you say it is a lie, vague
//! words are a promise of care broken by a cut, the reasons are weighed
//! person by person (section 13: the same cut lands softer on his mother
//! than on him when you told her why), screen actions name the promises
//! they break, a recruit who never comes closes his quietly, and a save
//! keeps it all.

use super::legacy::seat;
use crate::calendar::{Date, Level};
use crate::game::stats::{GameStats, StatLine};
use crate::player::{PlayingTime, Trait};
use crate::positions::Position;
use crate::world::folk::Team;
use crate::world::folk::leaving::Exit;
use crate::world::folk::parts::catalogue::{self, Fact};
use crate::world::folk::parts::warn::{self, Act};
use crate::world::folk::parts::{self, Ctx, Done, Draft, judge, reasons};
use crate::world::folk::rules::{Response, RuleKind, Ruling};
use crate::world::folk::talks::{self, PromiseTo};
use crate::world::seat::SeatGame;
use crate::world::{Stage, World};

/// Your college program and `n` linebackers on it, here all year.
fn room(n: usize) -> (World, usize, Vec<usize>) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let v: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    let you = w.career.as_ref().map(|c| c.coach).unwrap() as u32;
    let arrived = w.today.add(-300);
    for &i in &v {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1;
        q.college_seasons = 1;
        q.last_role = Some(PlayingTime::Backup);
        q.player.position = Position::LB;
        q.walk_on = false;
        q.trust = 0.6;
        q.trust_in = you;
        q.mood = 0.0;
        let id = q.player.id;
        w.programs[p].roster.push(i);
        w.training.arrived.push((id, arrived));
    }
    (w, p, v)
}

fn id(w: &World, i: usize) -> u32 {
    w.people[i].player.id
}

fn to(w: &World, i: usize) -> Ctx {
    Ctx { to: PromiseTo::Player(id(w, i)), family: false }
}

/// One of your games on `d`: each man's defensive snaps.
fn game(w: &mut World, p: usize, d: Date, lines: &[(u32, u32)]) {
    let opp = (0..w.programs.len()).find(|&j| j != p).unwrap();
    let mut stats = GameStats::default();
    for &(who, snaps) in lines {
        stats.players[0].insert(who, StatLine { snaps_def: snaps, games: 1, ..Default::default() });
    }
    w.seat_games.push(SeatGame {
        date: d,
        level: Level::College,
        teams: [p, opp],
        names: [w.program_name(p).to_string(), w.program_name(opp).to_string()],
        stats,
        replay: Vec::new(),
        marks: Vec::new(),
        gone: Vec::new(),
        spread: None,
        neutral: false,
        talks: Default::default(),
        whistle: None,
        mine: None,
        hurt: Vec::new(),
        rested: Vec::new(),
    });
}

#[test]
fn a_draft_becomes_parts_over_the_catalogue_and_its_card_says_how_its_judged() {
    let (w, _, v) = room(2);
    let c = to(&w, v[0]);
    let offers = catalogue::offers(&w, &c);
    for f in [Fact::Starts, Fact::Snaps, Fact::Position, Fact::Roster, Fact::Scholarship, Fact::YouStay] {
        assert!(offers.iter().any(|o| o.code == f.code()), "{} isn't offered", catalogue::entry(f).name);
    }
    // A club's draft and a pro's trade aren't a college coach's to promise.
    assert!(!offers.iter().any(|o| o.code == Fact::Drafted.code() || o.code == Fact::Club.code()));
    assert!(parts::build(&w, &c, &Draft { fact: Fact::Drafted.code(), ..Draft::default() }).is_err());

    let d = Draft { fact: Fact::Starts.code(), words: "You're my guy.".into(), ..Draft::default() };
    let s = parts::build(&w, &c, &d).unwrap();
    assert_eq!(s.parts.len(), 1);
    assert_eq!(s.parts[0].fact, Fact::Starts);
    assert!(s.plain.starts_with("that he starts"), "{}", s.plain);
    assert_eq!(s.words, "You're my guy.");
    assert!(!s.care && !s.lie && !s.recruit);
    let card = parts::preview(&w, &c, &d).unwrap();
    assert!(card.title.contains(&w.people[v[0]].name));
    assert!(!card.judged.is_empty() && !card.sees.is_empty());
    assert!(!card.read.is_empty() && !card.cost.is_empty());

    // Vague words are a promise of care, and your words keep 200 characters.
    let long = "x".repeat(400);
    let care = parts::build(&w, &c, &Draft { fact: 0, words: long, ..Draft::default() }).unwrap();
    assert!(care.care && care.parts.is_empty());
    assert_eq!(care.words.chars().count(), parts::WORDS_MAX + 3);
}

#[test]
fn a_part_read_every_day_breaks_the_day_it_turns_false() {
    let (mut w, _, v) = room(1);
    let c = to(&w, v[0]);
    let d = Draft { fact: Fact::Position.code(), arg: Position::LB as u16, ..Draft::default() };
    let k = parts::make(&mut w, &c, &d).unwrap();
    let today = w.today;
    let trust = w.people[v[0]].trust;
    judge::day(&mut w, today);
    assert!(w.folk.promises[k].kept.is_none(), "he still plays linebacker");
    w.people[v[0]].player.position = Position::S;
    judge::day(&mut w, today.add(1));
    let p = &w.folk.promises[k];
    assert_eq!(p.kept, Some(false));
    assert!(matches!(p.shape.as_deref().unwrap().parts[0].done, Some(Done::Broken(_))));
    assert!(w.people[v[0]].trust < trust, "a broken word costs his trust");
}

#[test]
fn a_part_over_his_games_keeps_three_in_four() {
    let (mut w, prog, v) = room(2);
    let c = to(&w, v[0]);
    let k = parts::make(&mut w, &c, &Draft { fact: Fact::Starts.code(), ..Draft::default() }).unwrap();
    let (me, mate) = (id(&w, v[0]), id(&w, v[1]));
    let today = w.today;
    for (g, mine) in [60, 60, 60, 10].into_iter().enumerate() {
        game(&mut w, prog, today.add(1 + g as i32), &[(me, mine), (mate, 60)]);
    }
    w.today = today.add(6);
    let p = w.folk.promises[k].clone();
    let part = p.shape.as_deref().unwrap().parts[0].clone();
    assert_eq!(judge::verdict(&w, &p, &part, part.day), Some(Done::Kept), "3 starts in 4 keeps it");
    game(&mut w, prog, today.add(5), &[(me, 10), (mate, 60)]);
    w.today = today.add(7);
    assert!(matches!(judge::verdict(&w, &p, &part, part.day), Some(Done::Broken(_))), "3 in 5 breaks it");
}

#[test]
fn a_part_false_the_day_you_say_it_is_a_lie() {
    let (w, prog, v) = room(1);
    let c = to(&w, v[0]);
    let inst = w.programs[prog].installed;
    let other = (inst.off + 1) % crate::world::systems::OFFENSES.len();
    let d = Draft { fact: Fact::System.code(), arg: catalogue::system_code(0, other), ..Draft::default() };
    let s = parts::build(&w, &c, &d).unwrap();
    assert!(s.lie, "your team doesn't run it today");
    let card = parts::preview(&w, &c, &d).unwrap();
    assert!(card.warn.iter().any(|x| x.contains("isn't true today")), "{:?}", card.warn);
    let now = Draft { arg: catalogue::system_code(0, inst.off), ..d };
    assert!(!parts::build(&w, &c, &now).unwrap().lie);
}

#[test]
fn the_same_cut_lands_by_the_reasons_each_person_sees() {
    let (mut w, _, v) = room(1);
    let i = v[0];
    let pid = id(&w, i);
    // He doesn't own his trouble: he plays it down or blames others.
    let tr = &mut w.people[i].player.personality.traits;
    tr.set(Trait::Professionalism, 3.0);
    tr.set(Trait::Ego, 18.0);
    tr.set(Trait::Temper, 17.0);
    w.people[i].cal.spring_ineligible = false;
    w.people[i].cal.fall_ineligible = false;
    let c = Ctx { to: PromiseTo::Player(pid), family: true };
    let k = parts::make(&mut w, &c, &Draft { fact: 0, ..Draft::default() }).unwrap();
    let today = w.today;
    // Your staff's read of him may already be a reason (only you see it).
    let p = w.folk.promises[k].clone();
    let base = reasons::weigh(&w, &p, i, today);
    assert!(base.family_key.is_some(), "his family heard it: their promise too");
    assert_eq!(base.family, 1.0, "his family sees nothing of your staff's read");
    // A team rule broken that only the room saw (extra running).
    w.folk.rules.rulings.push(Ruling {
        date: today.add(2),
        id: pid,
        kind: RuleKind::Curfew,
        response: Response::Running,
        star: false,
        held: 0,
        captain: 0,
    });
    w.today = today.add(5);
    let quiet = reasons::weigh(&w, &p, i, w.today);
    assert!(quiet.room < base.room, "the room saw it: {quiet:?} {base:?}");
    // You tell his family why: his mother finds it somewhat justified even
    // if the son doesn't agree.
    parts::tell(&mut w, k, true).unwrap();
    let p = w.folk.promises[k].clone();
    let told = reasons::weigh(&w, &p, i, w.today);
    assert!(told.family < quiet.family, "told, his family sees the reason");
    assert!(told.family < told.him, "{told:?}");
    assert!(told.family >= (1.0 - reasons::REASON_MAX) as f32 - 1e-6, "a reason never makes it free");
    // Then you cut him: broken, weighed by what each sees.
    let trust = w.people[i].trust;
    let seat = Team::seat(&w).unwrap();
    talks::he_left(&mut w, pid, seat, Exit::Released);
    assert_eq!(w.folk.promises[k].kept, Some(false));
    assert!(w.people[i].trust < trust);
    // A man with nothing against him (a recruit: no rulings, no staff read):
    // the full cost for everyone.
    let r = (0..w.people.len())
        .find(|&r| {
            w.people[r].stage == Stage::HighSchool
                && !w.people[r].cal.spring_ineligible
                && !w.people[r].cal.fall_ineligible
        })
        .unwrap();
    let c = to(&w, r);
    let k = parts::make(&mut w, &c, &Draft { fact: 0, ..Draft::default() }).unwrap();
    let p = w.folk.promises[k].clone();
    let none = reasons::weigh(&w, &p, r, w.today);
    assert_eq!((none.him, none.family, none.room, none.trail), (1.0, 1.0, 1.0, 1.0));
    assert!(none.family_key.is_none(), "his family didn't hear it");
}

#[test]
fn a_screen_action_names_the_promises_it_breaks() {
    let (mut w, _, v) = room(3);
    let (a, b) = (id(&w, v[0]), id(&w, v[1]));
    let (ca, cb, cc) = (to(&w, v[0]), to(&w, v[1]), to(&w, v[2]));
    parts::make(&mut w, &ca, &Draft { fact: Fact::Roster.code(), ..Draft::default() }).unwrap();
    parts::make(&mut w, &cb, &Draft { fact: Fact::YouStay.code(), ..Draft::default() }).unwrap();
    let cut = warn::breaks(&w, Act::Cut(a));
    assert_eq!(cut.len(), 1, "{cut:?}");
    assert!(cut[0].contains(&w.people[v[0]].name) && cut[0].contains("keeps his place"), "{}", cut[0]);
    assert!(warn::breaks(&w, Act::Cut(b)).is_empty(), "his promise isn't about his place");
    assert_eq!(warn::breaks(&w, Act::Leave).len(), 1);
    let team = Team::seat(&w).unwrap();
    if let Some(&(coach, _)) = catalogue::staff(&w, team).first() {
        let d = Draft { fact: Fact::CoachJob.code(), about: coach as u32, ..Draft::default() };
        parts::make(&mut w, &cc, &d).unwrap();
        let fire = warn::breaks(&w, Act::Fire(coach));
        assert!(fire.iter().any(|x| x.contains(&w.people[v[2]].name)), "{fire:?}");
    }
}

#[test]
fn a_recruit_who_goes_elsewhere_closes_his_quietly() {
    let (mut w, prog, _) = room(0);
    let i = (0..w.people.len())
        .find(|&i| {
            let q = &w.people[i];
            q.stage == Stage::HighSchool && q.college.is_none() && q.cal.signed.is_none()
        })
        .unwrap();
    let c = to(&w, i);
    let k = parts::make(&mut w, &c, &Draft { fact: 0, ..Draft::default() }).unwrap();
    assert!(w.folk.promises[k].shape.as_deref().unwrap().recruit);
    let today = w.today;
    judge::day(&mut w, today.add(1));
    assert!(w.folk.promises[k].kept.is_none(), "it waits for where he goes");
    let other = (0..w.programs.len()).find(|&j| j != prog).unwrap();
    w.people[i].stage = Stage::College;
    w.people[i].college = Some(other);
    judge::day(&mut w, today.add(2));
    assert!(w.folk.promises[k].quiet(), "it was his to take up");
}

#[test]
fn a_save_keeps_a_promise_of_parts() {
    let (mut w, _, v) = room(1);
    let c = Ctx { to: to(&w, v[0]).to, family: true };
    let d = Draft { fact: Fact::Snaps.code(), n: 0.4, side: Fact::Clean.code(), written: true, ..Draft::default() };
    let k = parts::make(&mut w, &c, &d).unwrap();
    let p = &w.folk.promises[k];
    let bytes = rmp_serde::to_vec_named(p).unwrap();
    let back: talks::Promise = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(back.kind, talks::PromiseKind::Parts);
    assert_eq!(back.shape, p.shape);
    assert_eq!(back.shape.as_deref().unwrap().side.len(), 1);
    assert!(back.terms.written);
}
