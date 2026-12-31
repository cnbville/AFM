//! Promises spoken with no key (custom promises lane PW5, the spec's
//! section 12): every promise a player hears reads right in his mouth
//! ("I'd start this season"), his family's ("he'd start this season") and
//! yours ("that you'd start this season"), every family and moment has
//! its lines in the bank, he answers your word in them by how far he
//! believes it, and a promise of parts no longer shows as "your word".

use super::legacy::seat;
use crate::player::PlayingTime;
use crate::positions::Position;
use crate::world::folk::claims::{self, Kind as PointKind};
use crate::world::folk::parts::catalogue::Fact;
use crate::world::folk::parts::speak::{self, Family, Moment, Voice};
use crate::world::folk::parts::{self, About, Ctx, Draft, Mark, Part, When};
use crate::world::folk::talks::{self, PromiseTo};
use crate::world::folk::voice::{Pen, bank};
use crate::world::{Stage, World};

/// Your college program and one linebacker on it, here all year.
fn room() -> (World, usize) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let you = w.career.as_ref().map(|c| c.coach).unwrap() as u32;
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(p);
    q.class_of = year - 1;
    q.college_seasons = 1;
    q.last_role = Some(PlayingTime::Backup);
    q.player.position = Position::LB;
    q.trust = 0.6;
    q.trust_in = you;
    let id = q.player.id;
    w.programs[p].roster.push(i);
    w.training.arrived.push((id, w.today.add(-300)));
    (w, i)
}

fn to(w: &World, i: usize) -> Ctx {
    Ctx { to: PromiseTo::Player(w.people[i].player.id), family: false }
}

fn mark(m: Mark) -> u8 {
    Mark::ALL.iter().position(|x| *x == m).unwrap() as u8
}

#[test]
fn a_promise_reads_right_in_every_voice() {
    let (mut w, i) = room();
    let c = to(&w, i);
    let k = parts::make(&mut w, &c, &Draft { fact: Fact::Starts.code(), ..Draft::default() }).unwrap();
    let p = w.folk.promises[k].clone();
    assert_eq!(speak::family(&w, &p), Some(Family::Role));
    let his = speak::words(&w, &p, Voice::His).unwrap();
    let kin = speak::words(&w, &p, Voice::Kin).unwrap();
    let yours = speak::words(&w, &p, Voice::Yours).unwrap();
    assert!(his.starts_with("I'd start "), "{his}");
    assert!(kin.starts_with("he'd start "), "{kin}");
    assert!(yours.starts_with("that you'd start "), "{yours}");

    // Your act in his mouth: nobody else at his spot.
    let d =
        Draft { fact: Fact::Signings.code(), arg: Position::LB as u16, mark: mark(Mark::AtMost), ..Draft::default() };
    let k = parts::make(&mut w, &c, &d).unwrap();
    let p = w.folk.promises[k].clone();
    assert_eq!(speak::family(&w, &p), Some(Family::Roster));
    let his = speak::words(&w, &p, Voice::His).unwrap();
    assert!(his.starts_with("you wouldn't sign another linebacker"), "{his}");
    assert!(speak::words(&w, &p, Voice::Yours).unwrap().starts_with("that I wouldn't sign"));

    // Vague words: care.
    let k = parts::make(&mut w, &c, &Draft::default()).unwrap();
    let p = w.folk.promises[k].clone();
    assert_eq!(speak::family(&w, &p), Some(Family::Care));
    assert_eq!(speak::words(&w, &p, Voice::His).unwrap(), "you'd take care of me");
    assert_eq!(speak::words(&w, &p, Voice::Kin).unwrap(), "you'd take care of him");

    // A built kind reads the same way: his starting job.
    talks::promise(&mut w, c.to, talks::PromiseKind::Start, 0);
    let p = w.folk.promises.last().unwrap().clone();
    assert_eq!(speak::family(&w, &p), Some(Family::Role));
    assert!(speak::words(&w, &p, Voice::His).unwrap().starts_with("I'd start"));

    // A position, a captaincy, his work and a building are each their own
    // talk, apart from his playing time.
    for (fact, arg, fam) in [
        (Fact::Position, Position::S as u16, Family::Position),
        (Fact::Work, 3 + Position::S as u16, Family::Position),
        (Fact::Work, 1, Family::Work),
        (Fact::Captain, 0, Family::Captain),
        (Fact::Drafted, 0, Family::Draft),
        (Fact::Room, 0, Family::Building),
    ] {
        let x = Part {
            fact,
            about: About::Him,
            arg,
            mark: Mark::AtLeast,
            n: 1.0,
            when: When::Games,
            from: w.today,
            day: w.today,
            year: w.year,
            base: 0.0,
            usage: None,
            weight: 1.0,
            done: None,
            on: None,
        };
        assert_eq!(Family::of(&x), Some(fam), "{fact:?} {arg}");
    }
}

#[test]
fn every_fact_a_player_hears_reads_in_every_voice() {
    let (w, _) = room();
    let today = w.today;
    for f in Fact::ALL {
        let arg = match f {
            Fact::Pledge => Position::LB as u16,
            Fact::Work => 3 + Position::S as u16,
            Fact::Help | Fact::Signings => Position::LB as u16,
            _ => 0,
        };
        let x = Part {
            fact: f,
            about: if f == Fact::CoachJob { About::Coach(0) } else { About::Him },
            arg,
            mark: if f == Fact::Signings { Mark::AtMost } else { Mark::AtLeast },
            n: if f == Fact::SchoolPay { 40_000.0 } else { 1.0 },
            when: When::Games,
            from: today,
            day: today.add(200),
            year: w.year,
            base: 0.0,
            usage: None,
            weight: 1.0,
            done: None,
            on: None,
        };
        if Family::of(&x).is_none() || f == Fact::Season {
            continue;
        }
        for v in [Voice::His, Voice::Kin, Voice::Yours] {
            let t = speak::part_words(&w, PromiseTo::Player(1), &x, v)
                .unwrap_or_else(|| panic!("{f:?} has no words in {v:?}"));
            assert!(!t.is_empty() && !t.contains('{') && !t.contains("  ") && !t.ends_with(' '), "{f:?} {v:?}: {t}");
            let words: Vec<&str> = t.split(' ').collect();
            match v {
                Voice::His => assert!(!words.iter().any(|x| ["he'd", "his", "him"].contains(x)), "{f:?}: {t}"),
                Voice::Kin => assert!(!words.iter().any(|x| ["I'd", "my", "me"].contains(x)), "{f:?}: {t}"),
                Voice::Yours => {
                    assert!(!words.iter().any(|x| ["he'd", "his", "him", "my", "me"].contains(x)), "{f:?}: {t}")
                }
            }
        }
    }
}

/// Every family and moment has lines, and each one he can say reads with
/// the promise filled in.
#[test]
fn he_answers_your_word_in_the_bank_by_how_far_he_believes_it() {
    let b = bank();
    for f in Family::ALL {
        for m in [
            Moment::Heard("good"),
            Moment::Heard("flat"),
            Moment::Heard("bad"),
            Moment::Broken,
            Moment::Reason,
            Moment::Unfair,
        ] {
            let key = speak::part_key(f, m, false);
            assert!(b.versions(&key).len() >= 6, "{key}: {}", b.versions(&key).len());
        }
        if f != Family::Care {
            for m in [Moment::Slipping, Moment::Kept] {
                let key = speak::part_key(f, m, false);
                assert!(b.versions(&key).len() >= 6, "{key}: {}", b.versions(&key).len());
            }
        }
    }
    let (mut w, i) = room();
    let c = to(&w, i);
    let k = parts::make(&mut w, &c, &Draft { fact: Fact::Starts.code(), ..Draft::default() }).unwrap();
    let p = w.folk.promises[k].clone();
    let his = speak::words(&w, &p, Voice::His).unwrap();
    let mut pen = Pen::take(&mut w, 7);
    let mut filled = 0;
    for band in ["good", "flat", "bad"] {
        for _ in 0..12 {
            let l = speak::line(&w, &mut pen, i, &p, Moment::Heard(band), false);
            assert!(!l.is_empty(), "a college linebacker says something at {band}");
            assert!(!l.contains('{') && !l.contains('}'), "{l}");
            filled += l.contains(&his) as usize;
        }
    }
    for m in [Moment::Slipping, Moment::Kept, Moment::Broken, Moment::Reason, Moment::Unfair] {
        let l = speak::line(&w, &mut pen, i, &p, m, false);
        assert!(!l.is_empty() && !l.contains('{'), "{m:?}: {l}");
    }
    // His family, in front of them.
    let l = speak::line(&w, &mut pen, i, &p, Moment::Heard("good"), true);
    assert!(!l.is_empty() && !l.contains('{'), "{l}");
    pen.put(&mut w);
    assert!(filled > 0, "some lines say the promise back: {his}");
}

#[test]
fn a_promise_of_parts_shows_as_what_you_said_not_your_word() {
    let (mut w, i) = room();
    let c = to(&w, i);
    let k = parts::make(&mut w, &c, &Draft { fact: Fact::Starts.code(), ..Draft::default() }).unwrap();
    // Due soon: on his sheet as an open promise.
    w.folk.promises[k].due = w.today.add(10);
    let sheet = claims::player(&w, i);
    let pt = sheet.get(PointKind::PromiseOpen).expect("an open promise on his sheet");
    let what = pt.get("promise").unwrap();
    assert!(what.starts_with("that you'd start"), "{what}");
    assert!(pt.get("said").unwrap().starts_with("I'd start"), "{:?}", pt.get("said"));
}

/// The real reason on a promise in your own words: he hears it and weighs
/// it when it breaks (section 9, rule 4); it stays open, where before it
/// closed at no cost.
#[test]
fn the_real_reason_on_your_own_words_stays_open_and_is_told() {
    let (mut w, i) = room();
    let id = w.people[i].player.id;
    let c = to(&w, i);
    let k = parts::make(&mut w, &c, &Draft { fact: Fact::Starts.code(), ..Draft::default() }).unwrap();
    // A rule broken: a reason on him.
    w.folk.rules.rulings.push(crate::world::folk::rules::Ruling {
        date: w.today,
        id,
        kind: crate::world::folk::rules::RuleKind::Curfew,
        response: crate::world::folk::rules::Response::Running,
        star: false,
        held: 0,
        captain: 0,
    });
    w.today = w.today.add(2);
    let n = w.folk.promises.len();
    let r = talks::rework(&mut w, i, k, talks::PAct::Real, None);
    assert!(!r.gone, "{:?}", r.outcome);
    assert_eq!(w.folk.promises.len(), n, "the promise stays");
    let s = w.folk.promises[k].shape.as_deref().unwrap();
    assert!(s.told & parts::TOLD_HIM != 0, "he was told");
}
