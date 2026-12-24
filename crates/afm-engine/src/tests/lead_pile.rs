//! Your staff works the pile of leads (`world/ground/pile.rs`; screen gaps
//! 12-22, gap 12): your personnel staff reads each lead's reel against your
//! level, brings a short list with reasons and watches its first full
//! tapes; and a senior's next step fits before he leaves school.

use crate::calendar::{Date, Weekday};
use crate::world::Stage;
use crate::world::World;
use crate::world::ground::leads::{self, Blank, Classes, How, Lead};
use crate::world::ground::pile;
use crate::world::scouting::{Kind, readers};

/// The tiny college seat with a class of next year's seniors: one kid's
/// film the best of his class, the other's the worst, each a lead.
fn seat() -> (World, usize, usize, usize) {
    let mut w = super::legacy::seat("college");
    let prog = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(17);
    let season = w.dates.season;
    let kids: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let q = &w.people[i];
            q.stage == Stage::HighSchool && !q.player.position.kicks()
        })
        .take(2)
        .collect();
    let (good, poor) = (kids[0], kids[1]);
    w.people[good].class_of = season + 1;
    w.people[poor].class_of = season + 2;
    let by = vec![(season + 1, vec![-1.0e9; 1000]), (season + 2, vec![1.0e9; 1000]), (season + 3, Vec::new())];
    let ceil = vec![(season + 1, vec![-1.0e9; 1000]), (season + 2, vec![1.0e9; 1000]), (season + 3, Vec::new())];
    w.ground.classes = Classes { day: Some(w.today), by, ceil, kids: Default::default() };
    for (&i, how) in [good, poor].iter().zip([How::Paper, How::Told]) {
        let kid = w.people[i].player.id;
        let since = w.today.add(-3);
        leads::add(&mut w, lead(kid, since, how));
    }
    (w, prog, good, poor)
}

fn lead(kid: u32, since: Date, how: How) -> Lead {
    Lead {
        kid,
        since,
        how,
        from: None,
        tipper: (how != How::Paper).then(|| "An alum".to_string()),
        man: None,
        level: 0,
        said: "He can play.".into(),
        height: None,
        forty: None,
        clock: None,
        claim: Some(1),
        projected: false,
        news: Vec::new(),
        word: None,
        dropped: false,
        closed: None,
        again: None,
    }
}

#[test]
fn the_staff_sorts_the_pile_and_brings_a_short_list() {
    let (mut w, prog, good, poor) = seat();
    assert!(w.year >= pile::REEL_YEAR);
    assert!(!readers::personnel(&w, prog).is_empty());
    let (gid, pid) = (w.people[good].player.id, w.people[poor].player.id);
    let before = pile::count(&w);
    assert_eq!((before.open, before.sorted, before.waiting), (2, 0, 2), "{before:?}");
    assert!(pile::short_list(&w).is_empty());
    let d = w.today.on_or_after(Weekday::Mon);

    // No time left this week: nothing read.
    pile::monday(&mut w, prog, d, &[(0, 0, 0)]);
    assert_eq!(pile::count(&w).sorted, 0);

    // One reel's time: the vouched-for name first, the paper's last.
    pile::monday(&mut w, prog, d, &[(0, 1, 0)]);
    assert!(pile::of(&w, pid).is_some() && pile::of(&w, gid).is_none());
    assert_eq!(pile::of(&w, pid).unwrap().claim, None, "the worst film in his class");

    // Time for both, and a full tape: the best film clears your level, is
    // the short list's first with its reasons, and his tape is watched.
    pile::monday(&mut w, prog, d.add(7), &[(0, 10, 2)]);
    let c = pile::count(&w);
    assert_eq!((c.sorted, c.cleared, c.below, c.waiting), (2, 1, 1, 0), "{c:?}");
    assert_eq!(pile::of(&w, gid).unwrap().claim, Some(2));
    assert_eq!(pile::of(&w, pid).unwrap().on, d, "a fresh sort isn't read again");
    let short = pile::short_list(&w);
    assert_eq!(short.iter().map(|p| p.kid).collect::<Vec<_>>(), vec![gid]);
    let why = pile::reasons(&w, &short[0]);
    assert!(why.len() >= 2, "{why:?}");
    assert!(why[0].contains("a sure thing"), "{why:?}");
    assert!(why.iter().any(|t| t.contains("paper")), "{why:?}");
    assert!(why.iter().all(|t| !t.contains(['{', '}'])), "{why:?}");
    let tape = leads::blanks(&w, gid).into_iter().find(|f| f.blank == Blank::Tape).unwrap();
    assert!(tape.filled.is_some(), "the short list's first full tape is in his file");
    assert!(
        w.scouting.dept.looks[&gid].iter().any(|l| l.kind == Kind::HsFilm && l.who >= readers::PERSONNEL),
        "watched by personnel"
    );
    assert_eq!(pile::words(&w, gid).0, "sure");
    assert_eq!(pile::words(&w, pid).0, "below");

    // Half a year on, his new film puts him back in the pile.
    pile::monday(&mut w, prog, d.add(pile::STALE + 7), &[(0, 10, 0)]);
    assert_eq!(pile::of(&w, pid).unwrap().on, d.add(pile::STALE + 7));

    // A job change takes the program's sorts with it.
    crate::world::ground::close(&mut w);
    assert!(w.ground.sorts.is_empty());
}

#[test]
fn a_seniors_next_step_fits_before_he_leaves_school() {
    let (mut w, _, good, poor) = seat();
    let camp = leads::next_camp(w.today);
    // A senior in the camp's year: measured at his school, never timed by
    // your staff, seen at his school once his last season is over.
    w.people[good].class_of = camp.year();
    w.people[poor].class_of = camp.year() + 1;
    assert!(!leads::camp_fits(&w, good) && leads::camp_fits(&w, poor));
    assert_eq!(Blank::Size.step(&w, good).kind, Some(Kind::Practice));
    assert_eq!(Blank::Speed.step(&w, good).kind, None);
    assert_eq!(Blank::Size.step(&w, poor).kind, Some(Kind::Camp));
    assert_eq!(Blank::Speed.step(&w, poor).kind, Some(Kind::Camp));
    let gid = w.people[good].player.id;
    let e = leads::fill(&mut w, gid, Blank::Speed).unwrap_err();
    assert!(e.contains("No camp"), "{e}");
    let ok = leads::fill(&mut w, gid, Blank::Size).unwrap();
    assert!(ok.contains("school") && !ok.contains("June"), "{ok}");
    assert!(w.scouting.dept.asks.iter().any(|a| a.0 == gid && a.1 == Kind::Practice));
    assert!(leads::blanks(&w, gid).iter().find(|f| f.blank == Blank::Size).unwrap().asked);
    // His last season over: a live look is a school visit too.
    w.people[good].class_of = w.today.year();
    assert!(leads::last_season_over(&w, good));
    assert!(Blank::Live.step(&w, good).what.contains("his school"));
}
