//! The option on your screens (option offense lane OP3): what an order from
//! the sideline does, the read kept on the play, and the flexbone in every
//! list of formations.

use crate::game::calling::{ANSWERS, Answer, Plan, answer_slot, run_fits};
use crate::game::flow::trace_snap_opt;
use crate::game::option::{Order, ReadMan, loses_job, orders};
use crate::game::playbook::*;
use crate::game::roster::{OffScheme, SheetCall};
use crate::game::stats::PlayRecord;
use crate::game::synthetic::synthetic_team;
use crate::player::Level;
use crate::positions::Position;
use crate::world::plans::{look_in, look_words};

/// `n` snaps of the run with your order, each with who carried it.
fn snaps(rc: RunConcept, order: Option<Order>, n: u64) -> Vec<(PlayRecord, Option<Position>)> {
    let a = synthetic_team("A", Level::FBS, 0.0, OffScheme::Option, 11);
    let b = synthetic_team("B", Level::FBS, 0.0, OffScheme::WestCoast, 22);
    let (group, back) = match rc {
        RunConcept::ZoneRead | RunConcept::SpeedOption => (Personnel::P11, Backfield::Shotgun),
        _ => (Personnel::Flex, Backfield::UnderCenter),
    };
    let mut call = OffCall::new(Formation::plain(group, back, 1.0), PlayKind::Run(rc), 1.0, false);
    call.order = order;
    let d = DefCall::new(DefPersonnel::Base, Coverage::Cover3, Pressure::Four);
    (0..n)
        .map(|s| {
            let r = trace_snap_opt(&a, &b, Level::FBS, call, d, 35.0, 4_100 + s, false);
            let who = r.carrier.and_then(|id| a.players.iter().find(|p| p.id == id)).map(|p| p.position);
            (r, who)
        })
        .collect()
}

/// How many of the snaps that came to the option (a fumbled snap never
/// does) are so.
fn count(all: &[(PlayRecord, Option<Position>)], f: impl Fn(&PlayRecord, Option<Position>) -> bool) -> usize {
    all.iter().filter(|x| x.0.option.is_some()).filter(|(r, p)| f(r, *p)).count()
}

/// Ordered to give, the back always has it; ordered to keep, the
/// quarterback carries and never pitches; ordered to pitch, he does unless
/// he is caught first.
#[test]
fn the_ball_goes_where_you_ordered_it() {
    const N: usize = 150;
    for rc in [RunConcept::TripleOption, RunConcept::Midline, RunConcept::ZoneRead] {
        let give = snaps(rc, Some(Order::Give), N as u64);
        assert_eq!(count(&give, |_, p| p == Some(Position::QB)), 0, "{rc:?} ordered given, kept");
        let keep = snaps(rc, Some(Order::Keep), N as u64);
        let kept = count(&keep, |_, p| p == Some(Position::QB));
        assert!(kept as f64 > 0.95 * N as f64, "{rc:?} ordered kept: {kept} of {N}");
        assert_eq!(count(&keep, |r, _| r.why.contains("on the pitch")), 0, "{rc:?} ordered kept, pitched");
    }
    for rc in [RunConcept::TripleOption, RunConcept::SpeedOption] {
        let pitch = snaps(rc, Some(Order::Pitch), N as u64);
        let out = count(&pitch, |r, _| r.option.as_ref().is_some_and(|o| o.went == Order::Pitch));
        assert!(out as f64 > 0.75 * N as f64, "{rc:?} ordered pitched: {out} of {N}");
    }
}

/// The record says who was read and what he took, agrees with where the
/// ball went, and calls the read right by that alone. On an order he read
/// nobody.
#[test]
fn the_read_is_kept_on_the_play() {
    let all = snaps(RunConcept::TripleOption, None, 300);
    let b = synthetic_team("B", Level::FBS, 0.0, OffScheme::WestCoast, 22);
    let (mut read, mut right) = (0, 0);
    for (r, who) in &all {
        // A bad snap never comes to a read.
        let Some(o) = r.option.as_ref() else { continue };
        assert_eq!((o.play, o.order), (RunConcept::TripleOption, None));
        assert_eq!(o.went == Order::Give, *who != Some(Position::QB) && !r.why.contains("on the pitch"), "{}", r.why);
        let fair = |m: &ReadMan, first: bool| {
            use crate::game::option::Duty::*;
            assert!(b.players.iter().any(|p| p.id == m.id), "he read one of his own");
            let best = match (m.took, first) {
                (Dive, true) => Order::Keep,
                (_, true) => Order::Give,
                (Pitch, false) => Order::Keep,
                (_, false) => Order::Pitch,
            };
            assert_eq!(m.right, m.did == best, "{m:?}");
        };
        o.first.iter().for_each(|m| fair(m, true));
        o.second.iter().for_each(|m| fair(m, false));
        if let Some(ok) = o.right() {
            read += 1;
            right += ok as usize;
            assert!(o.words(|_| "Him".into()).contains(if ok { "the right read" } else { "the wrong read" }));
        }
    }
    assert!(read > 200, "{read} of 300 with a man read");
    assert!(right * 10 > read * 7 && right < read, "{right} of {read} read right");
    for (r, _) in snaps(RunConcept::TripleOption, Some(Order::Keep), 40) {
        if let Some(o) = r.option.as_ref() {
            assert_eq!((o.order, o.right()), (Some(Order::Keep), None));
            assert!(o.words(|_| "Him".into()).starts_with("Ordered keep: he read nobody."));
        }
    }
    // Every other run has none.
    assert!(snaps(RunConcept::Power, None, 10).iter().all(|(r, _)| r.option.is_none()));
}

/// An order holds only on a play that takes it, and stands in the call's
/// words without hiding the play.
#[test]
fn an_order_belongs_to_its_play() {
    let f = Formation::plain(Personnel::Flex, Backfield::UnderCenter, 1.0);
    let mut c = OffCall::new(f, PlayKind::Run(RunConcept::Midline), 1.0, false);
    c.order = Some(Order::Pitch);
    assert_eq!(c.ordered(), None, "no pitch on the midline");
    c.order = Some(Order::Keep);
    assert!(c.describe().contains("ordered keep, midline"), "{}", c.describe());
    c.kind = PlayKind::Run(RunConcept::Power);
    assert_eq!(c.ordered(), None, "checked to another play");
    assert_eq!(play_in("tail motion, ordered pitch, triple option left"), "triple option left");
    assert_eq!(play_in("inside zone right"), "inside zone right");
    assert!(orders(RunConcept::RocketToss).is_empty());
}

/// Which group can run what, and saves from before the orders.
#[test]
fn a_sheet_from_before_still_reads() {
    assert!(run_fits(Personnel::Flex, RunConcept::TripleOption) && run_fits(Personnel::Flex, RunConcept::RocketToss));
    assert!(!run_fits(Personnel::P12, RunConcept::TripleOption));
    let old = (Personnel::Flex, Backfield::UnderCenter, Set::Doubles, PlayKind::Run(RunConcept::TripleOption));
    let call: SheetCall = crate::save::from_bytes(&rmp_serde::to_vec_named(&old).unwrap()).unwrap();
    assert_eq!(call, SheetCall(old.0, old.1, old.2, old.3, None, None));
    let new = SheetCall(old.0, old.1, old.2, old.3, Some(Order::Pitch), None);
    assert_eq!(crate::save::from_bytes::<SheetCall>(&rmp_serde::to_vec_named(&new).unwrap()).unwrap(), new);
    // Four answers by group became five.
    #[derive(serde::Serialize)]
    struct Was {
        answers: [Answer; 4],
    }
    let was = Was { answers: [Answer { pkg: 2, man: Some(0.4), rush: None }; 4] };
    let bytes = rmp_serde::to_vec_named(&was).unwrap();
    let week: crate::world::plans::Week = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(week.answers[..4], was.answers);
    assert_eq!(week.answers[4], Answer::default());
    assert_eq!(answer_slot(Personnel::Flex), Some(ANSWERS - 1));
    assert_eq!(Plan::default().answers.len(), ANSWERS);
}

/// A look in words comes back as the same look for every group, the
/// flexbone's too: they were read as 11 personnel's or lost.
#[test]
fn every_group_has_its_looks() {
    for g in LOOK_GROUPS {
        let f = Formation::plain(g, Backfield::UnderCenter, 1.0);
        let look = f.look();
        let words = look_words(look);
        assert!(words.starts_with(g.name()), "{words}");
        assert_eq!(look_in(&format!("{words} | power left"), ""), Some(look), "{words}");
    }
}

/// Assignment football is read as it plays: a disciplined man who sees it
/// leaves his job less, and nobody is certain either way.
#[test]
fn discipline_holds_the_option() {
    let b = synthetic_team("B", Level::FBS, 0.0, OffScheme::WestCoast, 22);
    let end = b.players.iter().find(|p| p.position == Position::EDGE).unwrap();
    let at = |d: f64, r: f64| loses_job(end, Level::FBS, d, r);
    assert!(at(40.0, 50.0) > at(60.0, 50.0) && at(60.0, 40.0) > at(60.0, 70.0));
    assert!(at(99.0, 99.0) >= 0.01 && at(1.0, 1.0) <= 0.4);
}

/// Your ordered option on the sheet is called with its order, and every
/// other option is read.
#[test]
fn the_sheet_carries_the_order() {
    let mut a = synthetic_team("A", Level::FBS, 0.0, OffScheme::Option, 11);
    let b = synthetic_team("B", Level::FBS, 0.0, OffScheme::WestCoast, 22);
    let line = |order| {
        SheetCall(
            Personnel::Flex,
            Backfield::UnderCenter,
            Set::Doubles,
            PlayKind::Run(RunConcept::TripleOption),
            order,
            None,
        )
    };
    a.prep.stick = 1.0;
    a.prep.sheet = vec![(crate::game::sheet::key(crate::game::sheet::FIRST, 0), vec![line(Some(Order::Keep))])];
    let (mut ordered, mut read) = (0, 0);
    for seed in 0..2 {
        let g = crate::game::flow::quick_game(&a, &b, Level::FBS, seed);
        for p in &g.stats.plays {
            let told = p.call.contains("ordered ");
            ordered += told as usize;
            if let Some(o) = &p.option {
                assert_eq!(o.order, told.then_some(Order::Keep), "{}", p.call);
                read += (o.order.is_none() && o.play == RunConcept::TripleOption) as usize;
            }
        }
        // AI staffs never order.
        assert!(g.stats.plays.iter().all(|p| p.offense == 0 || !p.call.contains("ordered ")));
    }
    assert!(ordered >= 10, "{ordered} ordered keeps called");
    assert!(read > 0, "no option read off the sheet");
}

/// You order an option on your sheet from the game plan: the dry and the
/// wet version both carry it, it is yours, and only a play that takes the
/// order gets it.
#[test]
fn you_order_an_option_on_your_sheet() {
    use crate::training::seat::{SheetKind, SheetPlay};
    use crate::world::plans::{Entry, Play, WET, YOURS, order_line, sheet_calls};
    let line = |rc, marks| Entry {
        k: crate::game::sheet::FIRST,
        play: Play::Off(SheetPlay {
            personnel: Personnel::Flex,
            backfield: Backfield::UnderCenter,
            set: Set::Doubles,
            play: SheetKind::Run(rc),
            hash: 0,
            order: None,
            look: None,
        }),
        why: String::new(),
        tests: String::new(),
        marks,
    };
    let mut off = vec![
        line(RunConcept::Midline, 0),
        line(RunConcept::Power, 0),
        line(RunConcept::Midline, WET),
        line(RunConcept::Power, WET),
    ];
    assert!(order_line(&mut off, 0, Some(Order::Pitch), true).is_err(), "no pitch on the midline");
    assert!(order_line(&mut off, 1, Some(Order::Give), true).is_err(), "nothing to order on power");
    assert!(order_line(&mut off, 9, None, true).is_err());
    let told = |off: &[Entry], wet: bool| {
        sheet_calls(off, wet, |_| None).iter().flat_map(|b| &b.1).filter(|c| c.4 == Some(Order::Give)).count()
    };
    order_line(&mut off, 0, Some(Order::Give), true).unwrap();
    assert_eq!((told(&off, false), told(&off, true)), (1, 1));
    assert!(off[0].marks & YOURS != 0 && off[0].why.contains("he gives it"), "{}", off[0].why);
    // Read again on this version only.
    order_line(&mut off, 0, None, false).unwrap();
    assert_eq!((told(&off, false), told(&off, true)), (0, 1));
}
