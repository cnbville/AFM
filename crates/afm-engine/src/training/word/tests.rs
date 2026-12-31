use super::*;
use crate::development::{SeasonContext, develop_season};
use crate::player::{Level, PlayingTime};
use crate::positions::Position;
use crate::rng::Rng;
use crate::world::Stage;
use crate::world::folk::holds;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::asks::{Asks, request_words};
use crate::world::folk::persona::deals::{self, Deals};
use crate::world::folk::persona::people::People;
use crate::world::folk::persona::terms::Offer;
use crate::world::folk::persona::wants::{Acting, Willing};
use crate::world::folk::usage::Usage;

/// Your college program with one ordinary sophomore on it.
pub(super) fn one_man() -> (World, usize) {
    let mut w = crate::tests::legacy::seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let you = w.career.as_ref().map(|c| c.coach).unwrap() as u32;
    let i =
        (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].player.age == 19).unwrap();
    let q = &mut w.people[i];
    (q.stage, q.college, q.class_of, q.college_seasons) = (Stage::College, Some(p), year - 1, 1);
    (q.last_role, q.trust, q.trust_in, q.mood) = (Some(PlayingTime::Backup), 0.6, you, 0.0);
    // A running back, in his body and in his training year.
    q.player.position = Position::RB;
    q.player.train.pos = Position::RB.index() as u8;
    w.programs[p].roster.push(i);
    makeup(&mut w, i, 10.0);
    (w, i)
}

/// Every trait he has at 10, and his work ethic and professionalism at `x`.
pub(super) fn makeup(w: &mut World, i: usize, x: f64) {
    let per = &mut w.people[i].player.personality;
    for t in Trait::ALL {
        per.traits.set(t, 10.0);
    }
    per.traits.set(Trait::Professionalism, x);
    per.work_ethic = x;
}

/// Mondays from today, `n` of them, on his sheet alone.
pub(super) fn weeks(w: &mut World, n: i32) {
    for _ in 0..n {
        w.today = w.today.add(1);
        while w.today.weekday() != crate::calendar::Weekday::Mon {
            w.today = w.today.add(1);
        }
        monday(w, w.today);
    }
}

fn upper_body() -> Request {
    Request::Other("work on your upper body tirelessly".into())
}

#[test]
fn an_ask_is_read_for_the_work_in_it() {
    let (w, i) = one_man();
    let p = &w.people[i].player;
    let read = |s: &str| on(p, &Request::Other(s.into()));
    assert_eq!(read("work on your upper body tirelessly"), Some(On::Skill(Attr::Strength)));
    assert_eq!(read("get your legs stronger in the weight room"), Some(On::Skill(Attr::LowerBody)));
    assert_eq!(read("watch more film"), Some(On::Film));
    assert_eq!(on(p, &Request::Weight(245.0)), Some(On::Weight(245)));
    assert_eq!(on(p, &Request::OwnWork("stay after practice".into())), Some(On::Extra));
    // No work of his own in it.
    for s in ["promise one thing", "lead the linebacker room in the weight room", "stop talking to the press"] {
        assert_eq!(read(s), None, "{s}");
    }
}

/// Class, a tutor and study hall are three things, and none is film; what
/// he does for other men's classes is not his own.
#[test]
fn schoolwork_is_read_for_what_it_is() {
    let (mut w, i) = one_man();
    let own = |w: &World, s: &str| all(w, i, &Request::OwnWork(s.into()));
    let ask = |w: &World, s: &str| all(w, i, &Request::Other(s.into()));
    assert_eq!(all(&w, i, &Request::Class), [On::Class]);
    for (s, on) in [
        ("going to every class", vec![On::Class]),
        ("a tutor for my chem class", vec![On::Tutor]),
        ("getting help with my classes", vec![On::Tutor]),
        ("study hall", vec![On::Hall]),
        ("study for my midterms", vec![On::Hall]),
        ("going to class and seeing my tutor twice a week", vec![On::Class, On::Tutor]),
        ("lifting for my upper body and going to class", vec![On::Skill(Attr::Strength), On::Class]),
        ("studying Georgia's fronts", vec![On::Film]),
        ("summer school", vec![On::Summer]),
        ("taking classes on campus this summer", vec![On::Summer]),
        ("picking up six credits this summer", vec![On::Summer]),
        ("going to class and summer school", vec![On::Class, On::Summer]),
        ("lifting this summer and going to class", vec![On::Skill(Attr::Strength), On::Class]),
        ("a tutor for my summer class", vec![On::Tutor]),
    ] {
        assert_eq!(own(&w, s), on, "{s}");
    }
    assert_eq!(ask(&w, "be at study hall every night"), [On::Hall]);
    assert_eq!(ask(&w, "stop skipping class"), [On::Class]);
    for s in ["go to summer school", "take summer classes", "stay here this summer and take two classes"] {
        assert_eq!(ask(&w, s), [On::Summer], "{s}");
    }
    for s in
        ["get the freshmen to class", "make sure the young guys go to class", "get the freshmen into summer school"]
    {
        assert_eq!(ask(&w, s), [], "{s}");
    }
    // A recruit of yours can give you summer school and nothing else; your
    // own high schooler's class is on his record too, and a pro has no
    // school.
    let y = w.year;
    (w.people[i].stage, w.people[i].class_of) = (Stage::HighSchool, y + 2);
    assert_eq!(own(&w, "going to class and summer school"), [On::Summer]);
    assert_eq!(all(&w, i, &Request::Class), []);
    let h = w.people[i].hs;
    let s = w.seat.as_mut().unwrap();
    (s.level, s.program) = (crate::calendar::Level::HighSchool, Some(h));
    assert_eq!(all(&w, i, &Request::Class), [On::Class]);
    assert_eq!(own(&w, "going to class and seeing my tutor twice a week"), [On::Class, On::Tutor]);
    assert_eq!(own(&w, "going to class and summer school"), [On::Class, On::Summer]);
    // In his last spring there is no summer left at your school.
    w.today = crate::calendar::Date::ymd(y, 5, 1);
    w.people[i].class_of = y;
    assert_eq!(own(&w, "summer school"), []);
    assert_eq!(own(&w, "see a tutor"), [On::Tutor]);
    w.people[i].stage = Stage::Pro;
    assert_eq!(own(&w, "see a tutor"), []);
}

/// A yes to class in a talk is his word, with your side hanging on it; a
/// tutor you set him up with is a real one; neither is football work.
#[test]
fn a_yes_to_class_is_his_word() {
    let (mut w, i) = one_man();
    let id = w.people[i].player.id;
    let him = Them::Player(id);
    let snaps = Usage { n: 0.5, share: true, ..Usage::default() };
    let offer = Offer { terms: vec![snaps], back: vec![Request::Class], ..Offer::default() };
    deals::agree(&mut w, &Deals { wants: &People }, him, &offer);
    let done = Asks.run(&mut w, him, &Request::Class).done;
    assert!(done[0].starts_with("He gave you his word to go to class, every day of it"), "{done:?}");
    assert_eq!(w.training.words[0].on, On::Class);
    assert_eq!(stakes(&w, id).len(), 1);
    let said = tutored(&mut w, id).unwrap();
    assert!(
        said.contains("gets a tutor. He gave you his word to see a tutor for his classes, 2 times a week"),
        "{said}"
    );
    let d = w.today.add(7);
    w.training.words.iter_mut().for_each(|x| x.weeks.push(Week { monday: d, done: 2, due: 2 }));
    assert!(did(&w.training, id, d).is_empty(), "no load on his legs");
    assert!(lifts(&w.training, &w.people[i].player, d, &[0.02; FAMILIES], None).is_empty());
    assert_eq!(sworn(&w.training, id), 0.0);
}

/// Every man goes most days, so class has its own bar; a man who skipped a
/// lot and halves it half kept his word.
#[test]
fn class_has_its_own_bar() {
    let (mut w, i) = one_man();
    let id = w.people[i].player.id;
    give(&mut w, id, On::Class, Effort::Does).unwrap();
    let x = &mut w.training.words[0];
    let mut read = |then: Option<u16>, missed: u32| {
        x.then = then;
        x.grade(60 - missed, 60)
    };
    assert_eq!([3, 4, 6, 7].map(|m| read(None, m)), [End::Kept, End::Partly, End::Partly, End::Broken]);
    assert_eq!([9, 10].map(|m| read(Some(30), m)), [End::Partly, End::Broken]);
}

#[test]
fn your_words_are_told_of_him() {
    assert_eq!(request_words(&upper_body()), "work on his upper body tirelessly");
    assert_eq!(
        request_words(&Request::Other("call me when you're back at your house".into())),
        "call you when he's back at his house"
    );
}

#[test]
fn a_yes_with_nothing_in_it_yet_holds_nobody() {
    let (mut w, i) = one_man();
    let him = Them::Player(w.people[i].player.id);
    let ran = Asks.run(&mut w, him, &Request::Other("promise one thing".into()));
    assert!(w.training.words.is_empty());
    assert!(ran.done[0].contains("haven't told him"), "{:?}", ran.done);
}

#[test]
fn whether_he_does_it_is_the_man() {
    let (mut w, i) = one_man();
    let first = w.today;
    let mut share = |x: f64, how: Effort| {
        let mut kept = [0; 3];
        makeup(&mut w, i, x);
        for s in 0..200 {
            (w.options.seed, w.today) = (s, first);
            w.training.words.clear();
            let id = w.people[i].player.id;
            give(&mut w, id, On::Skill(Attr::Strength), how).unwrap();
            weeks(&mut w, 13);
            kept[match w.training.words[0].end.unwrap().0 {
                End::Kept => 0,
                End::Partly => 1,
                _ => 2,
            }] += 1;
        }
        kept
    };
    let (worker, usual, lazy) = (share(15.0, Effort::Owns), share(10.0, Effort::Does), share(5.0, Effort::Motions));
    println!("kept, half, broken of 200: worker {worker:?}, usual {usual:?}, lazy {lazy:?}");
    assert!((170..200).contains(&worker[0]), "a worker nearly always keeps it: {worker:?}");
    assert!((60..=140).contains(&usual[0]) && usual[2] >= 10, "a usual man could go either way: {usual:?}");
    assert!((1..=30).contains(&lazy[0]) && lazy[2] >= 120, "a man who doesn't love the work: {lazy:?}");
}

#[test]
fn the_work_he_does_grows_him_and_the_work_he_skips_does_not() {
    let (mut w, i) = one_man();
    let id = w.people[i].player.id;
    give(&mut w, id, On::Skill(Attr::Strength), Effort::Does).unwrap();
    let d = w.today;
    // His training year, opened as a college staff opens it.
    let q = &mut w.people[i].player;
    let mut ctx = SeasonContext::new(Level::FBS, 15.0, PlayingTime::Starter);
    ctx.defer = true;
    develop_season(q, &ctx, &mut Rng::new("his-word".to_string()));
    assert!(q.train.pending());
    let sheet = |w: &mut World, done: u8| {
        w.training.words[0].weeks = vec![Week { monday: d, done, due: 3 }];
        lifts(&w.training, &w.people[i].player, d, &[0.02; FAMILIES], None)
    };
    w.people[i].player.attributes.set(Attr::Strength, 40.0);
    w.people[i].player.ceilings.set(Attr::Strength, 70.0);
    assert!(sheet(&mut w, 0).is_empty());
    let (one, three) = (sheet(&mut w, 1), sheet(&mut w, 3));
    assert_eq!(three[0].0, Attr::Strength);
    assert!((three[0].1 / one[0].1 - 3.0).abs() < 1e-9);
    // Twelve weeks of it beside the same weeks without.
    let week = [0.02; FAMILIES];
    let mut plain = w.people[i].player.clone();
    let mut sworn_in = plain.clone();
    for k in 0..12 {
        crate::training::land_with(&mut plain, &week, None, k, &[]);
        crate::training::land_with(&mut sworn_in, &week, None, k, &three);
    }
    let (a, b) = (plain.attributes.get(Attr::Strength), sworn_in.attributes.get(Attr::Strength));
    println!("strength after 12 weeks from 40: {a:.2} without his word, {b:.2} with every session");
    assert!(b > a);
    // A rating his job never asks for has no year to ride on: it moves too.
    let odd = [Attr::ArmStrength, Attr::KickPower, Attr::PuntPower]
        .into_iter()
        .find(|&x| !crate::training::defers(w.people[i].player.train.position(), x))
        .unwrap();
    w.people[i].player.attributes.set(odd, 30.0);
    w.people[i].player.ceilings.set(odd, 60.0);
    w.training.words[0].on = On::Skill(odd);
    let mut p = w.people[i].player.clone();
    lessons(&w.training, &mut p, d, &week);
    assert!(p.attributes.get(odd) > 30.0);
    // Film and extra work are hours of his own.
    w.training.words[0].on = On::Film;
    assert_eq!(sworn(&w.training, id), 2.0);
}

#[test]
fn an_injury_is_no_broken_word() {
    let (mut w, i) = one_man();
    let id = w.people[i].player.id;
    give(&mut w, id, On::Skill(Attr::Speed), Effort::Does).unwrap();
    let until = w.training.words[0].until;
    // A knee stops his sprints and not his bench.
    assert!(!able(On::Skill(Attr::Speed), Some(InjuryKind::Knee)));
    assert!(able(On::Skill(Attr::Strength), Some(InjuryKind::Knee)));
    w.training.words[0].weeks.push(Week { monday: w.today, done: 0, due: 0 });
    assert_eq!(w.training.words[0].pace(), Pace::New);
    assert_eq!(w.training.words[0].until, until);
}

#[test]
fn your_side_hangs_on_his() {
    let (mut w, i) = one_man();
    let id = w.people[i].player.id;
    let him = Them::Player(id);
    let snaps = Usage { n: 0.5, share: true, ..Usage::default() };
    let offer = Offer { terms: vec![snaps], back: vec![upper_body()], ..Offer::default() };
    assert_eq!(Asks.willing(&w, him, &upper_body()), Willing::Yes);
    deals::agree(&mut w, &Deals { wants: &People }, him, &offer);
    let done = Asks.run(&mut w, him, &upper_body()).done;
    assert!(
        done[0].starts_with("He gave you his word to lift for his upper body on his own, 3 times a week"),
        "{done:?}"
    );
    let k = w.folk.promises.iter().position(|p| p.to == PromiseTo::Player(id)).unwrap();
    assert_eq!(w.folk.promises[k].terms.cond, Cond::Work);
    assert_eq!(stakes(&w, id).len(), 1);
    // Open: neither done nor missed. Kept: yours is due. Broken: it isn't.
    let made = w.folk.promises[k].made;
    assert_eq!(held(&w, id, made), Some(None));
    for (end, met) in [(End::Kept, true), (End::Partly, false), (End::Broken, false)] {
        w.training.words[0].end = Some((end, w.today, None));
        assert_eq!(held(&w, id, made), Some(Some(met)));
    }
}

#[test]
fn it_comes_back_in_later_talks() {
    let (mut w, i) = one_man();
    makeup(&mut w, i, 3.0);
    let id = w.people[i].player.id;
    give(&mut w, id, On::Skill(Attr::Strength), Effort::Motions).unwrap();
    weeks(&mut w, 13);
    let x = &w.training.words[0];
    assert!(matches!(x.end, Some((End::Broken, ..))), "{x:?}");
    assert!(x.warned, "your staff said so while it could still be helped");
    assert!(to_him(&w, id)[0].contains("you didn't do it"));
    let marks = holds::between(&w, Them::Player(id));
    assert!(marks.iter().any(|m| m.good == Some(false) && m.words.contains("upper body")), "{marks:?}");
    assert!(!on_the_table(&w, id).unwrap().1);
    // Asked again, it is a new word.
    give(&mut w, id, On::Skill(Attr::Strength), Effort::Does).unwrap();
    assert_eq!(w.training.words.len(), 2);
}

/// A yes to summer school in a talk is his word, and one from a man in his
/// last year is told for what it is.
#[test]
fn a_yes_to_summer_school_is_his_word() {
    let (mut w, i) = one_man();
    let him = Them::Player(w.people[i].player.id);
    let ask = Request::OwnWork("go to summer school".into());
    let done = Asks.run(&mut w, him, &ask).done;
    assert!(done[0].starts_with("He gave you his word to go to summer school, "), "{done:?}");
    let x = &w.training.words[0];
    assert_eq!((x.on, x.pace()), (On::Summer, Pace::New));
    assert!(at_school(&w, x.id)[0].0.contains("his first day is "));
    assert!(to_him(&w, x.id)[0].contains("and your first day is "));
    w.training.words.clear();
    w.people[i].college_seasons = 9;
    let done = Asks.run(&mut w, him, &ask).done;
    assert!(done[0].contains("he'll be gone before summer school starts"), "{done:?}");
    assert!(w.training.words.is_empty());
}
