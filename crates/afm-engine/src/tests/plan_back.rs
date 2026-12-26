//! Lane J21: the plan's changes come back after the game. A play kept
//! against the cut mark, an added play, a play moved up, a cut, the "if
//! they do this" lines and a player instruction each get a line, and each
//! line is checked against the game's play log.

use crate::game::calling::Film;
use crate::game::playbook::{Backfield, Personnel, RunConcept, Set};
use crate::game::roster::IFS;
use crate::game::sheet;
use crate::game::stats::{GameStats, PlayRecord, PlayType};
use crate::game::synthetic::synthetic_league;
use crate::game::week::{Part, Show};
use crate::game::{GameSetup, play_game};
use crate::player::Level;
use crate::tendencies::Instruction;
use crate::training::seat::{SheetKind, SheetPlay};
use crate::world::plan_back::{self, Change, ChangeSet, Ctx, Kind};
use crate::world::plans::{
    CUT, DraftIn, Entry, KEPT, MOVED, ORDERS, Play, WET, YOURS, add_line, draft_sides, dsheet_calls, edit_line,
    sheet_calls, wet_script,
};

fn input() -> DraftIn {
    DraftIn {
        film: Film::default(),
        level: Level::FBS,
        two_from: 3.0,
        qb_run: 0.0,
        qb_legs: 0.0,
        seed: 20_261_207,
        favs: Vec::new(),
        tells: Vec::new(),
        designs: Vec::new(),
        players: 11,
        kill: 0.0,
        plan: Default::default(),
    }
}

fn qb_power() -> Play {
    Play::Off(SheetPlay {
        personnel: Personnel::P11,
        backfield: Backfield::Shotgun,
        set: Set::Doubles,
        play: SheetKind::Run(RunConcept::QbPower),
        hash: 0,
        order: None,
        look: None,
    })
}

fn script_at(list: &[Entry], n: usize) -> usize {
    (0..list.len()).filter(|&i| list[i].k == sheet::SCRIPT && list[i].marks & WET == 0).nth(n).unwrap()
}

/// Your week on the sheet: the script's first play carried his cut mark
/// and you kept it, you moved the script's fourth play up, you cut the
/// third first-down play and added a run to third and short.
fn your_week() -> (Vec<Entry>, Vec<Entry>, Vec<Entry>) {
    let teams = synthetic_league(Level::FBS, 2, 41);
    let (mut off, mut def) = draft_sides(&teams[0], &input(), [&[], &[]]);
    wet_script(&mut off);
    wet_script(&mut def);
    let first = script_at(&off, 0);
    off[first].marks |= CUT;
    edit_line(&mut off, first, "keep", true).unwrap();
    let fourth = script_at(&off, 3);
    edit_line(&mut off, fourth, "up", true).unwrap();
    let firsts: Vec<usize> =
        (0..off.len()).filter(|&i| sheet::split(off[i].k).0 == sheet::FIRST && off[i].marks & WET == 0).collect();
    let gone = off[firsts[2]].clone();
    edit_line(&mut off, firsts[2], "cut", true).unwrap();
    add_line(&mut off, sheet::THIRD_SHORT, 0, qb_power(), true).unwrap();
    (off, def, vec![gone])
}

#[test]
fn every_change_on_the_sheet_is_read_back() {
    let (off, _, cut) = your_week();
    assert!(off.iter().any(|e| e.marks & KEPT != 0), "the keep leaves its mark");
    assert!(off.iter().any(|e| e.marks & MOVED != 0), "the move leaves its mark");
    let mut out = Vec::new();
    plan_back::sheet_changes(&off, &cut, 0, Some(3), &mut out);
    let has = |f: &dyn Fn(&Kind) -> bool| out.iter().filter(|c| f(&c.kind)).count();
    assert_eq!(has(&|k| matches!(k, Kind::Kept(..))), 1, "one keep, though the line is on both versions");
    assert_eq!(has(&|k| matches!(k, Kind::Moved(..))), 1, "one move");
    assert_eq!(has(&|k| matches!(k, Kind::Added(..))), 1, "one addition");
    assert_eq!(has(&|k| matches!(k, Kind::Cut(..))), 1, "one cut");
    // The addition is yours alone; the rest overrule him.
    for c in &out {
        assert_eq!(c.by.is_some(), !matches!(c.kind, Kind::Added(..)), "{:?}", c.kind);
    }
    // A cut play back on its box is no cut.
    let mut again = off.clone();
    again.push(Entry { marks: 0, ..cut[0].clone() });
    let mut out = Vec::new();
    plan_back::sheet_changes(&again, &cut, 0, None, &mut out);
    assert!(!out.iter().any(|c| matches!(c.kind, Kind::Cut(..))));
}

/// Your team's game on your sheet, with every "if they do this" line on
/// and the quarterback told to take shots.
fn your_game(off: &[Entry], def: &[Entry], seed: u64) -> (GameStats, u32) {
    let mut teams = synthetic_league(Level::FBS, 2, 41);
    let home = &mut teams[0];
    home.prep.sheet = sheet_calls(off, false, |_| None);
    home.prep.wet = sheet_calls(off, true, |_| None);
    home.prep.dsheet = dsheet_calls(def, false);
    home.prep.dwet = dsheet_calls(def, true);
    home.prep.stick = 1.0;
    home.prep.dstick = 1.0;
    home.prep.ifs = (0..IFS.len() as u8).collect();
    home.prep.planned = true;
    let qb_id = crate::world::plans::starting_qb(home, crate::calendar::Level::College).unwrap();
    let qb = home.players.iter().position(|p| p.id == qb_id).unwrap();
    home.players[qb].orders.0.push(Instruction::TakeShots);
    let (home, away) = (teams[0].clone(), teams[1].clone());
    let s = GameSetup::new(&home, &away, Level::FBS, seed);
    (play_game(&s).stats, qb_id)
}

fn set_of(off: &[Entry], cut: &[Entry], qb: u32) -> ChangeSet {
    let mut changes = Vec::new();
    plan_back::sheet_changes(off, cut, 0, Some(3), &mut changes);
    for k in 0..IFS.len() as u8 {
        changes.push(Change { side: plan_back::if_side(k), kind: Kind::IfOn(k), by: Some(3) });
    }
    let shots = ORDERS.iter().position(|o| o.0 == Instruction::TakeShots).unwrap() as u8;
    changes.push(Change { side: 0, kind: Kind::Order(qb, shots), by: None });
    ChangeSet { date: crate::calendar::Date::ymd(2026, 9, 5), changes }
}

fn scrimmage(r: &PlayRecord) -> bool {
    matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble) && !r.nullified
}

#[test]
fn each_line_matches_the_play_log() {
    let (off, def, cut) = your_week();
    let kept = off.iter().find(|e| e.marks & KEPT != 0 && e.marks & WET == 0).unwrap().play;
    let (mut fired, mut kept_seen) = (0, 0);
    for seed in 0..6u64 {
        let (s, qb) = your_game(&off, &def, 900 + seed);
        let set = set_of(&off, &cut, qb);
        let lines = plan_back::lines(&s, 0, &set, Ctx::default());
        assert_eq!(lines.len(), set.changes.len(), "a line for every change");
        // A planned team's fired lines are kept, and each fired when its
        // trigger had shown and not before the game's first drive.
        for &(t, k, at, _) in &s.fired {
            assert_eq!(t, 0, "only the planned team's lines are kept");
            let upto: Vec<PlayRecord> = s.plays.iter().filter(|r| r.n <= at).cloned().collect();
            assert!(
                crate::game::flow::plan_trigger(k, &upto, 0, |_| true, |_| true).is_some(),
                "line {k} fired after snap {at} before its trigger showed"
            );
            fired += 1;
        }
        for (c, l) in set.changes.iter().zip(&lines) {
            match &c.kind {
                // The script's first play, kept against the cut mark: the
                // log's scripted snaps that ran it.
                Kind::Kept(_, p) => {
                    let Play::Off(sp) = p else { unreachable!() };
                    let name = match sp.play {
                        SheetKind::Run(r) => r.name().to_string(),
                        SheetKind::Pass(i) => crate::game::playbook::pass_concept(i as usize).name.to_string(),
                        SheetKind::Design(_) => unreachable!(),
                    };
                    let n = s
                        .plays
                        .iter()
                        .filter(|r| r.offense == 0 && scrimmage(r) && r.call_why == "the opening script")
                        .filter(|r| r.call.contains(&name))
                        .count() as u32;
                    assert!(l.snaps <= n && (n == 0 || l.snaps > 0), "kept: {} against {n}", l.snaps);
                    assert_eq!(*p, kept);
                    kept_seen += l.snaps;
                    assert!(l.view.is_some(), "his view where you overruled him");
                }
                // Third and short with your run: every snap counted is a
                // third or fourth and short that ran it.
                Kind::Added(_, _) => {
                    let n = s
                        .plays
                        .iter()
                        .filter(|r| r.offense == 0 && scrimmage(r) && r.down >= 3 && r.togo <= 3.0)
                        .filter(|r| r.call.contains("QB power"))
                        .count() as u32;
                    assert_eq!(l.snaps, n, "added: {}", l.came);
                    assert!(l.view.is_none(), "an addition overrules nobody");
                }
                // The first downs the cut play would have stood in.
                Kind::Cut(key, _, _) => {
                    let hash = sheet::split(*key).1;
                    let n = s
                        .plays
                        .iter()
                        .filter(|r| r.offense == 0 && scrimmage(r) && r.down == 1)
                        .filter(|r| hash == 0 || !matches!(r.hash, 1 | 2) || r.hash == hash)
                        .count() as u32;
                    assert_eq!(l.snaps, n, "cut: {}", l.came);
                    assert!(l.view.as_deref().is_some_and(|v| v.starts_with("I had it in")), "{:?}", l.view);
                }
                Kind::IfOn(k) => match s.fired.iter().find(|f| f.1 == *k) {
                    None => assert!(l.came.contains("never fired"), "{}", l.came),
                    Some(f) => assert!(l.came.contains(&format!("after the {}", ord(f.2))), "{}", l.came),
                },
                // Take shots: his throws 20 yards or more downfield.
                Kind::Order(id, _) => {
                    let n = s
                        .plays
                        .iter()
                        .filter(|r| !r.nullified && r.passer == Some(*id) && r.kind == PlayType::Pass)
                        .filter(|r| r.air_yards >= 20.0)
                        .count() as u32;
                    assert_eq!(l.snaps, n, "shots: {}", l.came);
                    if n == 0 {
                        assert!(l.came.starts_with("It never came up"));
                    }
                }
                _ => {}
            }
            // The numbers are the game page's: EPA and success over the
            // line's snaps, none without snaps.
            assert_eq!(l.epa.is_some(), l.snaps > 0, "{}", l.what);
            if let Some(x) = l.success {
                assert!((0.0..=100.0).contains(&x));
            }
        }
    }
    assert!(fired > 0, "some line fired in six games");
    assert!(kept_seen > 0, "the kept script play was run");
}

/// Your say on what the team shows comes back with how often it showed.
#[test]
fn your_say_on_the_week_is_read_back() {
    let (off, def, _) = your_week();
    let (s, _) = your_game(&off, &def, 950);
    let show = |part: Part, his, to| Change {
        side: if part.offense() { 0 } else { 1 },
        kind: Kind::Show(Show { part, his, to }),
        by: Some(3),
    };
    let changes = vec![show(Part::Heavy, 0, 2), show(Part::Rush, 1, -1), show(Part::Motion, 1, 0)];
    let set = ChangeSet { date: crate::calendar::Date::ymd(2026, 9, 5), changes };
    let v = plan_back::lines(&s, 0, &set, Ctx::default());
    let count = |ours: bool, f: &dyn Fn(&PlayRecord) -> bool| {
        s.plays.iter().filter(|r| (r.offense == 0) == ours && scrimmage(r) && f(r)).count()
    };
    let heavy = |r: &PlayRecord| ["12", "13", "22"].contains(&r.personnel.as_str());
    let (n, all) = (count(true, &heavy), count(true, &|_| true));
    assert_eq!(v[0].what, "You asked for far more tight ends");
    assert!(v[0].came.starts_with(&format!("Two tight ends or more on {n} of {all} snaps")), "{}", v[0].came);
    assert_eq!(v[0].snaps as usize, n);
    // Fewer blitzes: the numbers are on the snaps without one.
    assert_eq!(v[1].what, "You asked for fewer blitzes where the plan had more blitzes");
    assert_eq!(v[1].snaps as usize, count(false, &|r| !r.blitz));
    // A change you dropped has a count and his view, no numbers.
    assert_eq!(v[2].what, "You dropped the plan for more motion");
    assert!(v[2].snaps == 0 && v[2].epa.is_none() && v[2].view.is_some(), "{:?}", v[2]);
}

fn ord(n: u32) -> String {
    let s = match (n % 10, n % 100) {
        (1, x) if x != 11 => "st",
        (2, x) if x != 12 => "nd",
        (3, x) if x != 13 => "rd",
        _ => "th",
    };
    format!("{n}{s}")
}

#[test]
fn a_staff_game_keeps_no_fired_lines() {
    let teams = synthetic_league(Level::FBS, 2, 41);
    let s = play_game(&GameSetup::new(&teams[0], &teams[1], Level::FBS, 77)).stats;
    assert!(s.fired.is_empty(), "AI staffs' lines fire but are not kept");
    // Nothing of yours is marked yours.
    let (off, _) = draft_sides(&teams[0], &input(), [&[], &[]]);
    assert!(off.iter().all(|e| e.marks & (YOURS | KEPT | MOVED) == 0));
}
