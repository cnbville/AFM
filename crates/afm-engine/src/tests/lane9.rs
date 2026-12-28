//! Lane 9: the film room and being there. A session watched start to
//! finish (the snaps, the calls, the verdict, the report, your read), the
//! one ledger of film hours (SK60, SK61), a tired eye (SK59), and the
//! opponent's tape (SK54).

use crate::same::Same;
use crate::world::scouting::film::{self as fm, session, tape, time};
use crate::world::scouting::{self as sc, readers};
use crate::world::seat::{Job, You};
use crate::world::{Stage, World, WorldOptions};

fn nfl_world() -> World {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let t = (0..w.clubs.len())
        .filter(|&t| crate::world::franchise::active(t, w.year))
        .max_by_key(|&t| w.clubs[t].roster.len())
        .unwrap();
    let teaching = vec![12.0; crate::world::coach::GROUP_COUNT];
    let you: You = serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 16.0, "negotiating": 12.0 }
    }))
    .unwrap();
    w.start_career(&you, Job::Nfl(t), 7);
    // These tests read film into a blank file: the club's pro film from
    // before your first day (screen gap 10) taken out.
    w.scouting.dept.looks.clear();
    w.scouting.pro.ours.clear();
    w
}

/// Another club's starters: pros with a team that isn't yours.
fn pros(w: &World) -> Vec<u32> {
    let mine = match readers::seat_staff(w) {
        Some(readers::Staff::Club(t)) => Some(t),
        _ => None,
    };
    w.people
        .iter()
        .filter(|p| p.stage == Stage::Pro && p.pro.as_ref().and_then(|c| c.team).is_some_and(|t| Some(t) != mine))
        .filter(|p| !p.player.position.is_specialist())
        .map(|p| p.player.id)
        .take(30)
        .collect()
}

#[test]
fn a_session_watched_snap_by_snap_becomes_your_report() {
    let mut w = nfl_world();
    let ids = pros(&w);
    assert!(!ids.is_empty());
    let left0 = time::left(&w);
    assert!(left0 > 0.0, "an NFL head coach has film hours");
    ids.into_iter()
        .find(|&id| session::open_player(&mut w, id, tape::Cut::BestOpponent, session::Mode::Full, None).is_ok())
        .expect("a player with tape");
    let s = w.scouting.film.open.as_ref().unwrap();
    let n = s.snaps.len();
    assert!((3..=session::CUT_SNAPS).contains(&n), "a cut-up of a few snaps: {n}");
    assert!(s.ask.is_some(), "a question to settle");
    for st in &s.snaps[0].stills {
        assert!(!st.dots.is_empty(), "each still draws the men");
        // On a true-scale field, the key men by name (new bugs, Cain
        // 2026-11-04: the stills were too rough to read).
        let b = st.board.as_ref().expect("a true-scale still");
        assert_eq!(b.men.len(), 22, "everyone on the field");
        assert_eq!(b.men.iter().filter(|m| m.2 == 2).count(), 1, "him once");
        assert!(b.keys.iter().any(|k| k.1 == 1 && !k.2.is_empty()), "him by name: {:?}", b.keys);
        assert!(b.men.iter().all(|m| (b.win.0..=b.win.1).contains(&m.0)), "everyone in the frame: {:?}", b.win);
        assert!((3.0..10.0).contains(&b.hash), "the NFL's hashes: {}", b.hash);
    }
    // The right way up: at the snap the ball is on the line or in the
    // quarterback's hands behind it, the backs are behind the line and
    // nobody on defense is.
    let b = s.snaps[0].stills[0].board.as_ref().unwrap();
    if !s.snaps[0].special {
        assert!((-80..=10).contains(&b.ball.0), "the ball at the snap: {:?}", b.ball);
        let back: Vec<u8> = b.men.iter().filter(|m| m.0 < -5).map(|m| m.2.min(1)).collect();
        assert!(
            !back.is_empty() && back.iter().all(|&k| k == back[0]),
            "only the offense behind the line: {:?}",
            b.men
        );
    }
    assert!(s.snaps[0].stills[1].board.as_ref().unwrap().ring.is_some(), "a ring on him at the moment");
    assert_eq!(s.snaps[0].stills.len(), 3, "three stills a snap");
    // About one snap in three stops for a call.
    let calls = s.snaps.iter().filter(|x| x.call.is_some()).count();
    assert!((1..=n.div_ceil(3)).contains(&calls), "{calls} calls in {n}");
    let mut guard = 0;
    while w.scouting.film.open.as_ref().unwrap().step != 3 {
        guard += 1;
        assert!(guard < 4 * session::CUT_SNAPS + 10);
        let step = w.scouting.film.open.as_ref().unwrap().step;
        match step {
            0 => session::play(&mut w).unwrap(),
            1 => session::call(&mut w, 0).unwrap(),
            _ => {
                let _ = session::runback(&mut w);
                session::mark(&mut w, 0).unwrap();
                session::next(&mut w).unwrap();
            }
        }
    }
    let said = session::verdict(&mut w, 0).unwrap();
    assert!(said.contains("Saved to his file"), "{said}");
    assert!(w.scouting.film.open.is_none());
    let r = w.scouting.film.reports.last().unwrap();
    assert_eq!(r.watched as usize, n);
    assert_eq!(r.verdict, Some(0));
    assert!(!r.snaps.is_empty(), "a verdict keeps the stills for the look-back");
    // The film look is in his file under your name, today.
    let you = readers::you(&w).unwrap() as u32 + readers::COACH;
    let fm::Target::Player(pid) = r.target else { panic!() };
    assert!(w.scouting.dept.looks[&pid].iter().any(|l| l.who == you && l.date == w.today));
    // The hours came off the one ledger, 36 seconds a snap and more.
    let spent = left0 - time::left(&w);
    assert!(spent >= n as f32 * session::SNAP_MIN / 60.0 - 0.01, "spent {spent}");
    assert!((sc::own::film_left(&w) - time::left(&w)).abs() < 1e-4, "lane 7's ledger is the same");
}

// The full tape played straight through (Cain 2026-11-06, the game's
// temporary override): no stops for a call, every snap charged, run-backs
// while the hours last, the room in it, and saved on the same press with
// no verdict asked (Cain 2026-11-07, minor bug 312). It costs more than
// the quick watch and buys more: the same snaps studied, with the coach's
// own look, against a first look.
#[test]
fn the_full_tape_plays_through_and_buys_more_than_the_quick_watch() {
    let (mut wf, mut wq) = (nfl_world(), nfl_world());
    let ids = pros(&wf);
    let (left_f, left_q) = (time::left(&wf), time::left(&wq));
    let (mut full, mut quick, mut runbacks, mut seen_ids) = (Vec::new(), Vec::new(), 0usize, Vec::new());
    for &id in &ids {
        if full.len() == 4 {
            break;
        }
        if session::open_player(&mut wf, id, tape::Cut::BestOpponent, session::Mode::Full, None).is_err() {
            continue;
        }
        let n = wf.scouting.film.open.as_ref().unwrap().snaps.len();
        let said = session::run_through(&mut wf).unwrap();
        assert!(wf.scouting.film.open.is_none(), "saved on the same press, nothing left to ask");
        let r = wf.scouting.film.reports.last().unwrap().clone();
        // Out of hours, what was watched is saved at once.
        if (r.watched as usize) < n {
            break;
        }
        assert!(said.starts_with("Saved to his file") && !said.contains("calls"), "{said}");
        assert_eq!(r.mode, session::Mode::Full);
        assert!(r.verdict.is_some(), "no verdict asked: your read's answer is on the record");
        assert_eq!(r.calls.1, 0, "no calls asked");
        assert!(r.snaps.is_empty(), "no stills kept");
        let extra = r.minutes as f32 - n as f32 * session::SNAP_MIN;
        assert!(extra >= -0.5, "every snap charged: {} min for {n}", r.minutes);
        runbacks += (extra / session::RUNBACK_MIN).round().max(0.0) as usize;
        full.push(r);
        seen_ids.push(id);
        session::open_player(&mut wq, id, tape::Cut::BestOpponent, session::Mode::Quick, None).unwrap();
        quick.push(wq.scouting.film.reports.last().unwrap().clone());
    }
    assert!(full.len() >= 2, "full tapes watched: {}", full.len());
    let mins = |v: &[session::Report]| v.iter().map(|r| r.minutes as f32).sum::<f32>() / v.len() as f32;
    let got = |v: &[session::Report]| v.iter().map(|r| r.caught.len() as f32).sum::<f32>() / v.len() as f32;
    let snaps = |v: &[session::Report]| v.iter().map(|r| r.watched as f32).sum::<f32>() / v.len() as f32;
    // Each clear catch a session: your eye's (by 0) and the analyst's points.
    let raw = |w: &World, by: u8| {
        w.scouting.film.catches.iter().filter(|c| c.by == by && seen_ids.contains(&c.id)).count() as f32
            / seen_ids.len() as f32
    };
    eprintln!("eye catches a session: full {:.1} (+{:.1} analyst), quick {:.1}", raw(&wf, 0), raw(&wf, 1), raw(&wq, 0));
    eprintln!(
        "full tape: {:.1} min, {:.1} snaps, {:.1} caught, {runbacks} run-backs, coach in the room {} of {} | quick: {:.1} min, {:.1} snaps, {:.1} caught",
        mins(&full),
        snaps(&full),
        got(&full),
        full.iter().filter(|r| r.coach.is_some()).count(),
        full.len(),
        mins(&quick),
        snaps(&quick),
        got(&quick)
    );
    assert!(raw(&wf, 0) > raw(&wq, 0), "the full tape catches more than the quick watch");
    // The hours: snaps at 36 seconds and run-backs at 24, off the one ledger.
    let spent = left_f - time::left(&wf);
    let charged: f32 = full.iter().map(|r| r.minutes as f32).sum::<f32>() / 60.0;
    assert!((spent - charged).abs() < 0.05, "spent {spent} h, charged {charged} h");
    // The quick watch: 20 seconds a snap at game speed, at most 20 minutes.
    let quick_h: f32 = quick.iter().map(|r| r.minutes as f32).sum::<f32>() / 60.0;
    assert!((left_q - time::left(&wq) - quick_h).abs() < 0.05, "quick spent {} h", left_q - time::left(&wq));
    assert!(quick.iter().all(|r| r.minutes as f32 <= session::QUICK_MIN + 0.5));
    assert!(quick.iter().all(|r| r.coach.is_none()), "no coach in a quick watch");
}

// A full tape an older build left open (minor bug 312) is played through
// and saved with no verdict: the state the last build left in saves (every
// call cleared, waiting at the verdict), and a snap-by-snap tape stopped at
// a call after one call was made, which keeps its answer.
#[test]
fn a_full_tape_left_open_by_an_older_build_is_finished_without_asking() {
    let mut w = nfl_world();
    let ids = pros(&w);
    let mut ids = ids.into_iter();
    // Plays snap by snap until the tape stops for a call it hasn't made
    // (Some(at)), or reaches the verdict (None); `make` calls made first.
    let walk = |w: &mut World, mut make: usize| {
        for _ in 0..4 * session::CUT_SNAPS + 10 {
            match w.scouting.film.open.as_ref().unwrap().step {
                0 => session::play(w).unwrap(),
                1 if make > 0 => {
                    let right =
                        w.scouting.film.open.as_ref().map(|s| s.snaps[s.at].call.as_ref().unwrap().right).unwrap();
                    session::call(w, right).unwrap();
                    make -= 1;
                }
                1 => return Some(w.scouting.film.open.as_ref().unwrap().at),
                2 => session::next(w).unwrap(),
                _ => return None,
            }
        }
        panic!("the tape never ended");
    };
    // The last build: no calls, stopped at the verdict.
    let n = loop {
        let id = ids.next().expect("a player with film");
        if session::open_player(&mut w, id, tape::Cut::BestOpponent, session::Mode::Full, None).is_err() {
            continue;
        }
        let s = w.scouting.film.open.as_mut().unwrap();
        s.snaps.iter_mut().for_each(|x| x.call = None);
        let n = s.snaps.len();
        assert_eq!(walk(&mut w, 0), None);
        break n;
    };
    assert_eq!(w.scouting.film.open.as_ref().unwrap().step, 3, "waiting at the verdict");
    let said = session::run_through(&mut w).unwrap();
    assert!(w.scouting.film.open.is_none(), "saved, nothing left open: {said}");
    let r = w.scouting.film.reports.last().unwrap();
    assert_eq!((r.calls, r.watched as usize), ((0, 0), n), "no calls, every snap");
    assert!(r.verdict.is_some() && r.snaps.is_empty(), "your read's answer on the record, no stills");
    // An older build, snap by snap: one call made, stopped at the next.
    let (n, at) = loop {
        let id = ids.next().expect("a tape with two calls");
        assert!(time::left(&w) > 1.5, "the hours held out");
        if session::open_player(&mut w, id, tape::Cut::BestOpponent, session::Mode::Full, None).is_err() {
            continue;
        }
        let n = w.scouting.film.open.as_ref().unwrap().snaps.len();
        match walk(&mut w, 1) {
            Some(at) => break (n, at),
            None => {
                session::close(&mut w).unwrap();
            }
        }
    };
    assert!(at < n);
    session::run_through(&mut w).unwrap();
    assert!(w.scouting.film.open.is_none(), "saved, nothing left open");
    let r = w.scouting.film.reports.last().unwrap();
    assert!(r.verdict.is_some(), "no verdict asked: your read's answer is on the record");
    assert_eq!(r.watched as usize, n, "every snap played");
    assert_eq!(r.calls, (1, 1), "the call made keeps its answer");
}

#[test]
fn work_hours_set_the_film_and_a_long_day_tires_the_eye() {
    let mut w = nfl_world();
    let steady = time::budget(&w);
    time::set_work(&mut w, "junkie").unwrap();
    let junkie = time::budget(&w);
    assert!((junkie - steady - 30.0).abs() < 0.01, "the extra hours go to film: {steady} -> {junkie}");
    time::set_work(&mut w, "cruising").unwrap();
    assert!(time::budget(&w) < steady);
    time::set_work(&mut w, "junkie").unwrap();
    assert_eq!(time::tiredness(&w), 0.0, "fresh in the morning");
    time::charge(&mut w, 6.0, None);
    assert!(time::tiredness(&w) > 0.3, "six hours in, things slip by");
    // A new day is fresh again.
    w.advance_day();
    assert!(time::tiredness(&w) < 0.2);
}

#[test]
fn watch_it_quick_is_twenty_seconds_a_snap_on_your_hours() {
    let mut w = nfl_world();
    let ids = pros(&w);
    let before = time::left(&w);
    let id = ids.into_iter().find(|&id| sc::own::watch_film(&mut w, id).is_ok()).expect("a quick watch");
    let after = time::left(&w);
    let r = w.scouting.film.reports.last().unwrap();
    // Minor bug 318: his snaps once at game speed, 20 seconds each, at
    // most 20 minutes (it was 20 minutes for 12 snaps).
    let mins = r.watched as f32 * session::QUICK_SNAP_MIN;
    assert!((before - after - mins / 60.0).abs() < 0.01, "spent {} h for {} snaps", before - after, r.watched);
    assert!(mins <= session::QUICK_MIN + 0.01);
    assert_eq!(r.target, fm::Target::Player(id));
    assert_eq!(r.mode, session::Mode::Quick);
    assert!(r.calls.1 == 0, "no calls in a quick watch");
}

#[test]
fn a_tight_read_from_tape_is_exact_for_what_the_tape_shows() {
    let mut w = nfl_world();
    let id = pros(&w)[0];
    let i = sc::place(&w, id).unwrap();
    let a = crate::attributes::Attr::Speed;
    let truth = w.people[i].player.attributes.get(a);
    for k in 0..12 {
        w.scouting.film.catches.push(fm::Catch {
            id,
            attr: a.index() as u8,
            v: (truth + if k % 2 == 0 { 1.0 } else { -1.0 }) as f32,
            sd: 1.2,
            date: w.today,
            by: 1,
            key: 0,
            lean: 0.0,
            game: 0,
            form: 0.0,
        });
    }
    let c = fm::catches_of(&w, id)[a.index()].unwrap();
    assert_eq!(c.1, 0.0);
    assert!((c.0 - truth).abs() < 1e-9, "exact: the real number today");
}

#[test]
fn one_cut_up_at_a_time_and_the_same_snap_counts_once() {
    let mut w = nfl_world();
    let ids = pros(&w);
    let mut open = ids
        .iter()
        .copied()
        .filter(|&id| session::open_player(&mut w, id, tape::Cut::BestOpponent, session::Mode::Full, None).is_ok());
    let first = open.next().expect("a player with tape");
    drop(open);
    let other = ids.iter().copied().find(|&id| id != first).unwrap();
    let e = session::open_player(&mut w, other, tape::Cut::BestOpponent, session::Mode::Quick, None).unwrap_err();
    assert_eq!(e, session::OPEN);
    assert!(matches!(w.scouting.film.open.as_ref().unwrap().target, fm::Target::Player(p) if p == first));
    session::close(&mut w).unwrap();
    // The same cut-up quick, three days running: a snap's read is kept
    // once, however often it is watched.
    for _ in 0..3 {
        session::open_player(&mut w, first, tape::Cut::BestOpponent, session::Mode::Quick, None).unwrap();
        w.advance_day();
    }
    let c = &w.scouting.film.catches;
    assert!(!c.is_empty());
    for (k, a) in c.iter().enumerate() {
        assert!(
            !c[k + 1..].iter().any(|b| a.key != 0
                && a.key == b.key
                && a.id == b.id
                && a.attr == b.attr
                && a.by == b.by),
            "a snap read twice"
        );
    }
}

/// A man's tape is his side of the ball (new bugs, Cain 2026-11-04): a
/// corner the coach also plays on offense is a corner on film, never a
/// ball carrier, and the press-and-man cut-up asks the press question.
#[test]
fn his_tape_is_his_side_of_the_ball() {
    use crate::positions::Position;
    use tape::Role;
    let w = nfl_world();
    let mut checked = 0;
    for id in pros(&w) {
        let Ok(t) = tape::player_tape(&w, id) else { continue };
        let pos = w.people.iter().find(|p| p.player.id == id).unwrap().player.position;
        let off =
            matches!(pos, Position::QB | Position::RB | Position::WR | Position::TE | Position::OT | Position::IOL);
        for s in t.snaps.iter().filter(|s| !s.special) {
            let wrong = if off {
                matches!(s.role, Role::Cover | Role::Zone | Role::Rusher | Role::RunStop)
            } else {
                matches!(
                    s.role,
                    Role::Passer | Role::Target | Role::Route | Role::PassPro | Role::RunBlock | Role::Carrier
                )
            };
            assert!(!wrong, "a {} on the other side: {} ({})", pos.name(), s.job, s.sit);
        }
        checked += 1;
        if checked >= 6 {
            break;
        }
    }
    assert!(checked > 0, "some tape to check");
    assert_eq!(fm::words::cut_ask(Position::CB, tape::Cut::Pressure), Some("cb_press"));
    assert_eq!(fm::words::cut_ask(Position::CB, tape::Cut::ThirdDowns), None);
}

/// Six hours of tape and no read (Cain 2026-11-04): your film counts the
/// day you watch it, every attribute gets a read (a wide guess where the
/// tape can't show it), each cut-up narrows what film shows, and what
/// your eye caught builds into one note a trait.
#[test]
fn film_reads_every_attribute_and_narrows_with_tape() {
    use crate::attributes::{ATTRIBUTE_COUNT, Attr};
    use crate::world::scouting::{file, yours};
    let mut w = nfl_world();
    let staff = readers::seat_staff(&w).unwrap();
    let fresh: Vec<u32> = pros(&w).into_iter().filter(|&id| readers::read(&w, staff, id).is_none()).collect();
    assert!(!fresh.is_empty(), "players your staff hasn't seen");
    let id = fresh
        .into_iter()
        .find(|&id| session::open_player(&mut w, id, tape::Cut::BestOpponent, session::Mode::Full, None).is_ok())
        .expect("a player nobody has seen, with tape");
    let read = |w: &World| {
        let sr = readers::read(w, staff, id);
        yours::own_read(w, staff, id, sr.as_ref().map(|x| &x.2))
    };
    assert!(read(&w).is_none(), "nothing of him has reached you yet");
    // The first snap: a read on every attribute already.
    session::play(&mut w).unwrap();
    let mid = read(&w).expect("a read from the first snap");
    assert!(mid.attrs.iter().all(Option::is_some), "every attribute from the first snap");
    // Through the cut-up: your verdict saves it, and your read and your
    // staff's have every attribute today, not in three weeks.
    let mut guard = 0;
    while w.scouting.film.open.as_ref().unwrap().step != 3 {
        guard += 1;
        assert!(guard < 4 * session::CUT_SNAPS + 10);
        match w.scouting.film.open.as_ref().unwrap().step {
            0 => session::play(&mut w).unwrap(),
            1 => session::call(&mut w, 0).unwrap(),
            _ => session::next(&mut w).unwrap(),
        }
    }
    session::verdict(&mut w, 2).unwrap();
    let one = read(&w).expect("your read");
    assert_eq!(one.attrs.iter().filter(|a| a.is_some()).count(), ATTRIBUTE_COUNT);
    let (_, _, f) = readers::read(&w, staff, id).expect("your look in his file today");
    assert!(f.attrs.iter().all(|a| a.range().is_some()), "your staff's file too");
    // What film can't show is a wide guess, never something an eye saw.
    let i = sc::place(&w, id).unwrap();
    let com = Attr::Communication.index();
    assert!(f.attrs[com].guess && !f.attrs[com].seen);
    assert!(one.attrs[com].unwrap().1 >= file::GUESS_SD * file::visibility(&w, i) - 1e-6);
    // The notes: one a trait, each caught no more often than shown.
    let r = w.scouting.film.reports.last().unwrap();
    let lines: Vec<String> = r.notes.iter().map(session::Note::line).collect();
    assert_eq!(r.caught[..r.notes.len()], lines[..], "the report's list is the notes");
    for n in &r.notes {
        assert!(!n.seen.is_empty() && n.seen.len() <= n.of as usize, "{n:?}");
        assert_eq!(r.notes.iter().filter(|m| m.attr == n.attr).count(), 1, "one note a trait");
    }
    // More cut-ups narrow what film shows; the guess stays wide.
    let speed = Attr::Acceleration.index();
    let before = one.attrs[speed].unwrap().1;
    let mut done = 0;
    for cut in tape::Cut::ALL {
        w.advance_day();
        if session::open_player(&mut w, id, cut, session::Mode::Quick, None).is_ok() {
            done += 1;
        }
        let _ = session::close(&mut w);
    }
    assert!(done >= 2, "more cut-ups of him");
    let more = read(&w).unwrap();
    assert!(more.attrs[speed].unwrap().1 < before, "{} -> {}", before, more.attrs[speed].unwrap().1);
    assert!(more.attrs[com].unwrap().1 >= file::GUESS_SD * file::visibility(&w, i) - 1e-6);
    // A game of his is one look, however many of its snaps and however
    // often you watch it (minor bug 338): the looks are the games those
    // cut-ups played, each report's new games add up to them, the cut-ups
    // after the first (one game) brought more of his games, and they
    // never pass his season's film. Six cut-ups are six looks only when
    // his tape puts them on six games, so the looks are not held against
    // the number of watches.
    let looks = yours::cut_ups(&w, id).0;
    let new: usize = (w.scouting.film.reports.iter())
        .filter(|r| r.target == fm::Target::Player(id))
        .map(|r| r.new_games.unwrap_or(0) as usize)
        .sum();
    assert_eq!(looks, new, "one look a game of his, however often watched");
    assert!(looks > 1 && looks <= 3 * session::TAPE_SETS as usize, "{looks} looks from {} cut-ups", done + 1);
}

#[test]
fn what_your_eye_caught_builds_up() {
    use fm::words::note_head;
    assert!(note_head(&[0], 6).contains("Not a read yet"));
    assert!(note_head(&[3, 3], 6).contains("both times"));
    assert!(note_head(&[0, 0, 0, 0], 4).contains("every snap that showed it"));
    assert!(note_head(&[0, 0, 1], 6).contains("mostly"));
    assert!(note_head(&[4, 1, 3], 6).starts_with("up and down"));
    let n = session::Note { attr: 0, seen: vec![(0, 1), (2, 1), (4, 2)], downs: vec![], of: 5 };
    assert!(n.settled());
    let m = session::Note { attr: 0, seen: vec![(0, 0), (2, 3)], downs: vec![], of: 5 };
    assert!(!m.settled());
    assert!(
        fm::words::running(crate::positions::Position::CB, crate::attributes::Attr::Press, 1, 3).contains("3rd time")
    );
}

// The film overhaul (Cain 2026-11-07, thread "Make film watching rewards
// logical", minor bugs 317-322): every question's ratings are on the snaps
// that test them, a watch again plays snaps you haven't seen, your eye
// settles near him and not on him, no catch is lost, and the report says
// what the tape gave you.

/// Pros of a position with a team that isn't yours.
fn of_pos(w: &World, pos: crate::positions::Position) -> Vec<u32> {
    let mine = match readers::seat_staff(w) {
        Some(readers::Staff::Club(t)) => Some(t),
        _ => None,
    };
    w.people
        .iter()
        .filter(|p| p.stage == Stage::Pro && p.pro.as_ref().and_then(|c| c.team).is_some_and(|t| Some(t) != mine))
        .filter(|p| p.player.position == pos)
        .map(|p| p.player.id)
        .collect()
}

#[test]
fn every_question_reads_ratings_his_snaps_show() {
    use crate::attributes::{ATTRIBUTE_COUNT, Attr};
    use crate::positions::Position::*;
    let w = nfl_world();
    for pos in [QB, RB, WR, TE, OT, IOL, EDGE, DT, LB, CB, S] {
        let mut shows = [0usize; ATTRIBUTE_COUNT];
        let mut tapes = 0;
        // Six men's tapes, from six clubs. With three men, a receiver room
        // whose first three starters drew no deep shot showed no ball
        // tracking (step 4a's bodies reshuffled the test world's rosters).
        // The first six men were still only two clubs' rooms, one offense
        // each, and after lane SF7's reshuffle those two rooms' tight ends
        // drew no contested ball in 83 targets, where the test world's
        // tight end tapes contest 10% of theirs (185 of 1,823).
        let mut clubs = Vec::new();
        for id in of_pos(&w, pos) {
            if tapes == 6 {
                break;
            }
            let club = sc::place(&w, id).and_then(|i| w.people[i].pro.as_ref()).and_then(|c| c.team);
            if clubs.contains(&club) {
                continue;
            }
            let Ok(t) = tape::player_tape(&w, id) else { continue };
            if t.snaps.len() < 40 {
                continue;
            }
            clubs.push(club);
            tapes += 1;
            for s in &t.snaps {
                for c in &s.cues {
                    shows[c.0.index()] += 1;
                }
            }
        }
        assert!(tapes > 0, "{pos:?}: a starter with tape");
        for q in fm::words::asks(pos) {
            for a in q.attrs {
                assert!(shows[a.index()] > 0, "{pos:?} {}: {} on no snap of {tapes} tapes", q.key, a.label());
            }
        }
        // The questions Cain asked: composure under pressure and the deep ball.
        if pos == QB {
            for a in [Attr::Composure, Attr::DeepAccuracy, Attr::ArmStrength, Attr::MediumAccuracy] {
                assert!(shows[a.index()] >= 3, "{}: {} snaps", a.label(), shows[a.index()]);
            }
        }
    }
    // Before you watch, each cut-up says how many of its snaps show each
    // of the question's ratings, and one shows the deep ball.
    let qb =
        of_pos(&w, QB).into_iter().find(|&id| tape::player_tape(&w, id).is_ok_and(|t| t.snaps.len() >= 40)).unwrap();
    let pv = session::preview(&w, qb, Some("qb_throws"));
    assert!(!pv.is_empty());
    assert!(pv.iter().all(|p| p.shows.len() == 3 && p.fresh == p.snaps), "{pv:?}");
    assert!(pv.iter().any(|p| p.shows.iter().any(|s| s.0 == Attr::DeepAccuracy.index() as u8 && s.1 > 0)), "{pv:?}");
}

#[test]
fn a_watch_again_plays_snaps_you_havent_seen() {
    let mut w = nfl_world();
    let mine = |w: &World, id: u32| w.scouting.film.watched.iter().filter(|x| x.0 == id).count();
    // A starter with a full cut-up of third downs.
    let id = pros(&w)
        .into_iter()
        .find(|&id| {
            session::open_player(&mut w, id, tape::Cut::ThirdDowns, session::Mode::Quick, None).is_ok()
                && w.scouting.film.reports.last().unwrap().watched >= 20
        })
        .expect("a starter with third downs on tape");
    let mut seen = mine(&w, id);
    for k in 1..=3 {
        let pv = session::preview(&w, id, None);
        let p = pv.iter().find(|p| p.cut == tape::Cut::ThirdDowns).unwrap().clone();
        assert_eq!(p.fresh, p.snaps, "watch {k}: the preview offers only snaps new to you: {p:?}");
        session::open_player(&mut w, id, tape::Cut::ThirdDowns, session::Mode::Quick, None).unwrap();
        let r = w.scouting.film.reports.last().unwrap();
        assert!(r.watched > 0);
        assert_eq!(r.fresh, Some(r.watched), "watch {k}: every snap new to you");
        let now = mine(&w, id);
        assert_eq!(now, seen + r.watched as usize, "watch {k}: kept for the next watch");
        seen = now;
    }
}

#[test]
fn your_eye_settles_near_him_not_on_him() {
    let mut w = nfl_world();
    let id = pros(&w)[0];
    let i = sc::place(&w, id).unwrap();
    let a = crate::attributes::Attr::Speed;
    let truth = w.people[i].player.attributes.get(a);
    // Two thousand catches of your eye, each its own snap, all leaning
    // the same way: the read narrows to the lean and stays there.
    let lean = fm::lean_sd(session::lasting_eye(&w, w.people[i].player.position), a);
    let miss = lean * fm::eye_lean(&w, id, a);
    for k in 0..2000u64 {
        let noise = if k % 2 == 0 { 2.0 } else { -2.0 };
        w.scouting.film.catches.push(fm::Catch {
            id,
            attr: a.index() as u8,
            v: (truth + miss + noise) as f32,
            sd: 2.0,
            date: w.today,
            by: 0,
            key: (k + 1) << 8 | 1,
            lean: lean as f32,
            game: 0,
            form: 0.0,
        });
    }
    let c = fm::catches_of(&w, id)[a.index()].unwrap();
    assert!(c.1 >= lean - 1e-6, "never tighter than your eye's lean: sd {}", c.1);
    assert!(c.1 < lean + 0.1, "settled at it: sd {}", c.1);
    assert!((c.0 - truth - miss).abs() < 0.05, "near him, where your eye leans");
    // A catch made with another eye's lean (an older save's, a tired week,
    // another position) is moved to your eye's as it is now: the read
    // doesn't move with it.
    for c in w.scouting.film.catches.iter_mut().filter(|c| c.id == id).step_by(2) {
        c.v -= (miss - 0.5 * miss) as f32;
        c.lean = (0.5 * lean) as f32;
    }
    let moved = fm::catches_of(&w, id)[a.index()].unwrap();
    assert!((moved.0 - c.0).abs() < 1e-3 && (moved.1 - c.1).abs() < 1e-6, "{c:?} -> {moved:?}");
    // The eye's lean is part of every catch of a session, the same for a
    // man's trait whenever you look; an elite eye's is under a point, an
    // ordinary eye's three to five (minor bug 352), widest on what film
    // hides best.
    let (elite, ordinary) = (fm::lean_sd(20.0, a), fm::lean_sd(10.0, a));
    assert!(elite < 1.0 && (3.0..5.0).contains(&ordinary), "lean: a 20 eye {elite}, a 10 eye {ordinary}");
    assert!(fm::lean_sd(10.0, crate::attributes::Attr::PlayRecognition) > ordinary, "widest on what film hides");
    assert_eq!(fm::eye_lean(&w, id, a), fm::eye_lean(&w, id, a));
}

/// Cain 2026-11-08 ("Bigger gap"): after a season of his tape a 10 eye's
/// read of a trait stays near ±4 and a 20 eye's near ±1 (minor bug 352).
#[test]
fn a_weak_eye_stays_wide_after_a_season_of_tape() {
    let mut w = nfl_world();
    let id = pros(&w)[0];
    let a = crate::attributes::Attr::Composure;
    let truth = w.people[sc::place(&w, id).unwrap()].player.attributes.get(a);
    let read = |w: &mut World, eye: f64| {
        let you = readers::you(w).unwrap();
        w.coaches[you].yours.as_mut().unwrap().evaluation = eye;
        let sharp = sc::file::sharp(eye);
        w.scouting.film.catches.retain(|c| c.id != id);
        // Twelve games, twenty catches of the trait in each.
        for k in 0..240u64 {
            w.scouting.film.catches.push(fm::Catch {
                id,
                attr: a.index() as u8,
                v: (truth + if k % 2 == 0 { 1.0 } else { -1.0 }) as f32,
                sd: (3.5 * sharp) as f32,
                date: w.today,
                by: 0,
                key: (k + 1) << 8 | 1,
                lean: fm::lean_sd(eye, a) as f32,
                game: (k % 12 + 1) << 8 | 3,
                form: (fm::GAME_SD * sharp) as f32,
            });
        }
        fm::catches_of(w, id)[a.index()].unwrap().1
    };
    let (elite, ordinary, weak) = (read(&mut w, 20.0), read(&mut w, 10.0), read(&mut w, 5.0));
    assert!((1.0..1.2).contains(&elite), "a 20 eye after a season: sd {elite}");
    assert!((4.2..4.8).contains(&ordinary), "a 10 eye after a season: sd {ordinary}");
    assert!(weak > ordinary + 2.0, "a 5 eye wider still: sd {weak}");
}

/// Your eye on his tape is one read (minor bug 352): your film looks of
/// him and your eye's catches share your eye's lasting misjudgment, so
/// your read of a trait your eye caught never gets past it; and more of
/// anything never widens a read: another watch, a trait your eye catches
/// for the first time, tape of one of your own players beside your
/// practices, or a look in your club's file under your head coach's code
/// (where the club's copy of a watch or an asked workout counts once).
#[test]
fn your_tape_shares_your_eye_and_more_never_widens_a_read() {
    use crate::attributes::{ATTRIBUTE_COUNT, Attr};
    use crate::world::scouting::{file, yours};
    let mut w = nfl_world();
    let staff = readers::seat_staff(&w).unwrap();
    let own = |w: &World, id: u32| {
        let sr = readers::read(w, staff, id);
        yours::own_read(w, staff, id, sr.as_ref().map(|x| &x.2)).expect("your read").attrs
    };
    let no_wider = |was: &[Option<(f64, f64)>], now: &[Option<(f64, f64)>], what: &str| {
        for k in 0..ATTRIBUTE_COUNT {
            if let (Some(b), Some(a)) = (was[k], now[k]) {
                assert!(a.1 <= b.1 + 1e-9, "{what}: {} went from sd {} to {}", Attr::ALL[k].label(), b.1, a.1);
            }
        }
    };
    // Another club's man nobody has seen: a watch of his tape.
    let fresh: Vec<u32> = pros(&w).into_iter().filter(|&id| readers::read(&w, staff, id).is_none()).collect();
    let id = fresh
        .into_iter()
        .find(|&id| session::open_player(&mut w, id, tape::Cut::BestOpponent, session::Mode::Full, None).is_ok())
        .expect("a man nobody has seen, with tape");
    session::run_through(&mut w).unwrap();
    let one = own(&w, id);
    let i = sc::place(&w, id).unwrap();
    let pos = w.people[i].player.position;
    let e = session::lasting_eye(&w, pos);
    // A trait your eye caught reads no closer than its misjudgment, unless
    // your analyst's points caught it too (they carry none).
    let (mut caught, mut helped) = ([false; ATTRIBUTE_COUNT], [false; ATTRIBUTE_COUNT]);
    for c in w.scouting.film.catches.iter().filter(|c| c.id == id) {
        if c.by == 0 {
            caught[c.attr as usize] = true;
        } else {
            helped[c.attr as usize] = true;
        }
    }
    assert!(caught.iter().filter(|&&c| c).count() >= 5, "traits your eye caught");
    for a in Attr::ALL.into_iter().filter(|a| caught[a.index()] && !helped[a.index()]) {
        let r = one[a.index()].unwrap();
        assert!(r.1 >= fm::lean_sd(e, a) - 1e-9, "{}: sd {} under the eye's {}", a.label(), r.1, fm::lean_sd(e, a));
    }
    // The first catch of a trait the tape read but your eye hadn't caught.
    let a = Attr::ALL
        .into_iter()
        .find(|a| !caught[a.index()] && one[a.index()].is_some() && file::sees(sc::Kind::ProFilm, *a).is_some())
        .expect("a trait the tape read and your eye hadn't caught");
    let truth = w.people[i].player.attributes.get(a);
    w.scouting.film.catches.push(fm::Catch {
        id,
        attr: a.index() as u8,
        v: (truth + 2.0) as f32,
        sd: 8.0,
        date: w.today,
        by: 0,
        key: 0x3520_0001,
        lean: fm::lean_sd(e, a) as f32,
        game: 0x3520_0003,
        form: (fm::GAME_SD * file::sharp(e)) as f32,
    });
    let two = own(&w, id);
    no_wider(&one, &two, "a first catch");
    // Another watch, the same day.
    let more = tape::Cut::ALL.into_iter().any(|cut| {
        session::open_player(&mut w, id, cut, session::Mode::Full, None).is_ok() && session::run_through(&mut w).is_ok()
    });
    assert!(more, "another cut-up of him");
    no_wider(&two, &own(&w, id), "another watch");
    // Two watches the same day: one look in his file, one copy in your
    // club's.
    let t = match staff {
        readers::Staff::Club(t) => t,
        _ => unreachable!("an NFL seat"),
    };
    let hc = crate::world::pro::scouts::HC;
    let copies = w.clubs[t].files.get(&id).map_or(0, |f| f.iter().filter(|l| l.who == hc && l.date == w.today).count());
    assert_eq!(copies, 1, "two watches the same day, one copy");
    // One of yours: your practices read him every week; his tape joins
    // them and never widens them.
    let roster: Vec<u32> = w.clubs[t]
        .roster
        .iter()
        .map(|&i| &w.people[i].player)
        .filter(|p| !p.position.is_specialist())
        .map(|p| p.id)
        .collect();
    let mut done = false;
    for id in roster {
        let before = own(&w, id);
        if session::open_player(&mut w, id, tape::Cut::BestOpponent, session::Mode::Full, None).is_ok() {
            session::run_through(&mut w).unwrap();
            let after = own(&w, id);
            no_wider(&before, &after, "your own man's tape");
            // The club's file keeps a copy of that watch the same day under
            // the head coach's code: one watch counts once.
            let file = w.clubs[t].files.get(&id).cloned().unwrap_or_default();
            assert!(file.iter().any(|l| l.who == hc && l.date == w.today), "the club's copy of your watch");
            w.clubs[t].files.get_mut(&id).unwrap().retain(|l| !(l.who == hc && l.date == w.today));
            assert_eq!(after, own(&w, id), "the club's copy of your watch counts once");
            w.clubs[t].files.insert(id, file);
            // A look of the club's own under the head coach's code (the
            // board's spring film study, weeks ago): yours too, never wider.
            use crate::world::pro::scouts::LookKind;
            let looks = |w: &World| yours::own_read(w, staff, id, None).map_or(0, |r| r.looks);
            let n = looks(&w);
            let weeks_ago = w.today.add(-60);
            sc::dept::club_look(&mut w, t, id, hc, LookKind::Coach, weeks_ago);
            assert_eq!(looks(&w), n + 1, "the club's own look is yours");
            let spring = own(&w, id);
            no_wider(&after, &spring, "an old look in the club's file");
            // A workout you asked for: filed under the head coach's code,
            // with the club's copy, yesterday, when you also practised him.
            // It counts once, whatever else you did with him that day.
            // Each act files its own copy, as the trips, the workouts you
            // ask for and the film room do (`dept::club_copy`).
            let act = |w: &mut World, who: u32, kind: sc::Kind, lk: LookKind, d: crate::calendar::Date| {
                if sc::dept::add(w, id, who, kind, d) {
                    sc::dept::club_copy(w, t, id, lk, d);
                }
            };
            let board = |w: &mut World, kind: LookKind, d: crate::calendar::Date| {
                w.clubs[t].files.get_mut(&id).unwrap().push(crate::world::pro::scouts::Look { who: hc, kind, date: d });
            };
            let yesterday = w.today.add(-1);
            act(&mut w, hc as u32, sc::Kind::Workout, LookKind::Coach, yesterday);
            act(&mut w, hc as u32, sc::Kind::Workout, LookKind::Coach, yesterday);
            assert_eq!(looks(&w), n + 2, "the asked workout counts once");
            let worked = own(&w, id);
            no_wider(&spring, &worked, "an asked workout");
            // The board's film study filed the same day, beside the
            // workout's copy: an act of its own.
            board(&mut w, LookKind::Coach, yesterday);
            assert_eq!(looks(&w), n + 3, "the board's study beside your workout");
            let studied = own(&w, id);
            no_wider(&worked, &studied, "the board's study beside your workout");
            // The board's look first (a specialist's pro day at dawn), then
            // your trip to it: both count.
            let me = readers::COACH + readers::you(&w).unwrap() as u32;
            let pro_day = w.today.add(-2);
            board(&mut w, LookKind::Coach, pro_day);
            assert_eq!(looks(&w), n + 4, "the board's pro-day look");
            let boards = own(&w, id);
            act(&mut w, me, sc::Kind::ProDay, LookKind::Coach, pro_day);
            assert_eq!(looks(&w), n + 5, "your trip beside the board's look");
            let tripped = own(&w, id);
            no_wider(&boards, &tripped, "your trip beside the board's look");
            // Two acts of yours the same Tuesday (an asked workout and a
            // workout trip), then the board's study that day: three looks.
            let tuesday = w.today.add(-3);
            act(&mut w, hc as u32, sc::Kind::Workout, LookKind::Coach, tuesday);
            act(&mut w, me, sc::Kind::Workout, LookKind::Coach, tuesday);
            assert_eq!(looks(&w), n + 7, "two acts the same day");
            let two_acts = own(&w, id);
            no_wider(&tripped, &two_acts, "two acts the same day");
            board(&mut w, LookKind::Coach, tuesday);
            assert_eq!(looks(&w), n + 8, "the board's study beside two acts of yours");
            let all = own(&w, id);
            no_wider(&two_acts, &all, "the board's study beside two acts of yours");
            // A save from before this: a watch from the stands filed a film
            // copy on the day you closed it, with no other look of yours
            // that day. It counts once: its stands report is the look.
            use crate::world::scouting::film::Target;
            let closed = w.today.add(-4);
            let report = w.scouting.film.reports.iter().rev().find(|r| r.target == Target::Player(id));
            let mut stands = report.expect("your watch's report").clone();
            (stands.mode, stands.date) = (session::Mode::Live, closed);
            w.scouting.film.reports.push(stands);
            assert_eq!(looks(&w), n + 8, "a report from the stands is no look of its own");
            board(&mut w, LookKind::Film, closed);
            assert_eq!(looks(&w), n + 8, "an old save's copy of a watch from the stands");
            assert_eq!(own(&w, id), all, "an old save's copy of a watch from the stands");
            done = true;
            break;
        }
    }
    assert!(done, "one of yours with tape");
}

#[test]
fn a_game_is_one_look_however_many_catches() {
    let mut w = nfl_world();
    let id = pros(&w)[0];
    let a = crate::attributes::Attr::Speed;
    let i = sc::place(&w, id).unwrap();
    let truth = w.people[i].player.attributes.get(a) as f32;
    // Your eye's lasting misjudgment rides on every catch; the games' part
    // is what is left of the read without it.
    let lean = fm::lean_sd(session::lasting_eye(&w, w.people[i].player.position), a);
    let push = |w: &mut World, n: u64, games: u64| {
        w.scouting.film.catches.retain(|c| c.id != id);
        for k in 0..n {
            w.scouting.film.catches.push(fm::Catch {
                id,
                attr: a.index() as u8,
                v: truth + if k % 2 == 0 { 2.0 } else { -2.0 },
                sd: 2.0,
                date: w.today,
                by: 0,
                key: (k + 1) << 8 | 1,
                lean: lean as f32,
                game: (k % games + 1) << 8 | 3,
                form: 3.0,
            });
        }
        let sd = fm::catches_of(w, id)[a.index()].unwrap().1;
        (sd * sd - lean * lean).sqrt()
    };
    // Two hundred catches of one game read him no better than the game:
    // what it showed of him is that game.
    let one = push(&mut w, 200, 1);
    assert!((3.0..3.05).contains(&one), "one game: sd {one}");
    // The same two hundred over ten games read him about three times as
    // well, and a game more always helps.
    let ten = push(&mut w, 200, 10);
    assert!(ten < one / 2.5 && ten > 0.9, "ten games: sd {ten}");
    let eleven = push(&mut w, 220, 11);
    assert!(eleven < ten, "a game more: {ten} -> {eleven}");
    // Every eye's game shows some of him and hides some, an elite eye's less.
    const { assert!(fm::GAME_SD > 0.0) };
    assert!(fm::GAME_SD * sc::file::sharp(20.0) < fm::GAME_SD * sc::file::sharp(10.0));
}

#[test]
fn catches_past_the_cap_fold_and_keep_the_read() {
    let mut w = nfl_world();
    let ids = pros(&w);
    let (old, busy) = (ids[0], ids[1]);
    let a = crate::attributes::Attr::Speed;
    let push = |w: &mut World, id: u32, n: usize, base: u64| {
        let d = w.today;
        for k in 0..n {
            // Your eye's catches, thirty a game, and one in ten your
            // analyst's points.
            let by = u8::from(k % 10 == 0);
            w.scouting.film.catches.push(fm::Catch {
                id,
                attr: a.index() as u8,
                v: 70.0 + (k % 5) as f32 + (k / 30) as f32 * 0.3,
                sd: if by == 1 { 6.0 } else { 3.0 + (k % 3) as f32 },
                date: d,
                by,
                key: (base + k as u64) << 8 | 1,
                lean: if by == 0 { 1.0 } else { 0.0 },
                game: if by == 0 { (base + (k / 30) as u64) << 8 | 3 } else { 0 },
                form: if by == 0 { 2.0 } else { 0.0 },
            });
        }
    };
    push(&mut w, old, 300, 1);
    let before = fm::catches_of(&w, old)[a.index()].unwrap();
    push(&mut w, busy, fm::CATCHES_KEPT, 10_000);
    let busy_before = fm::catches_of(&w, busy)[a.index()].unwrap();
    fm::compact(&mut w.scouting.film.catches, w.today);
    assert!(w.scouting.film.catches.len() <= fm::CATCHES_KEPT, "{}", w.scouting.film.catches.len());
    let after = fm::catches_of(&w, old)[a.index()].unwrap();
    assert!(before.1 > 0.5, "a range, not the exact number: {before:?}");
    assert!((after.0 - before.0).abs() < 0.01 && (after.1 - before.1).abs() < 0.01, "{before:?} -> {after:?}");
    // Each game folds into one catch of that game, which reads as its
    // catches did: the man whose own catches were split by the cut too.
    let busy_after = fm::catches_of(&w, busy)[a.index()].unwrap();
    assert!((busy_after.0 - busy_before.0).abs() < 0.01 && (busy_after.1 - busy_before.1).abs() < 0.01);
    // A game folded, then watched again: its new catches join the same
    // look, so the game's own look isn't counted twice (sd 2 a game here,
    // and your eye's lean: one game reads no tighter than about 2.5).
    let third = ids[2];
    let eye = |w: &mut World, n: u64, base: u64, game: u64, date: crate::calendar::Date| {
        for k in 0..n {
            w.scouting.film.catches.push(fm::Catch {
                id: third,
                attr: a.index() as u8,
                v: 70.0,
                sd: 3.0,
                date,
                by: 0,
                key: (base + k) << 8 | 1,
                lean: 1.0,
                game,
                form: 2.0,
            });
        }
    };
    let g = 77 << 8 | 3;
    let today = w.today;
    eye(&mut w, 30, 5_000_000, g, today);
    let one = |w: &World| fm::catches_of(w, third)[a.index()].unwrap().1;
    let was = one(&w);
    let len = w.scouting.film.catches.len();
    push(&mut w, busy, len, 100_000);
    fm::compact(&mut w.scouting.film.catches, w.today);
    let mine: Vec<&fm::Catch> = w.scouting.film.catches.iter().filter(|c| c.id == third).collect();
    assert!(mine.len() == 1 && mine[0].game == g, "one catch of the game, its key kept: {}", mine.len());
    assert!((one(&w) - was).abs() < 0.01, "{was} -> {}", one(&w));
    eye(&mut w, 200, 6_000_000, g, today);
    assert!(one(&w) > 2.2 && one(&w) < was, "two hundred more of a game already folded: {was} -> {}", one(&w));
    // Every catch its own game and over a year old: they fold into one
    // catch a man, trait and eye, so the store stays bounded.
    let mut w = nfl_world();
    let year = crate::calendar::Date(w.today.0 - 400);
    let n = fm::CATCHES_KEPT + 2;
    for k in 0..n as u64 {
        w.scouting.film.catches.push(fm::Catch {
            id: busy,
            attr: a.index() as u8,
            v: 70.0,
            sd: 3.0,
            date: year,
            by: 0,
            key: (2_000_000 + k) << 8 | 1,
            lean: 1.0,
            game: (3_000_000 + k) << 8 | 3,
            form: 2.0,
        });
    }
    fm::compact(&mut w.scouting.film.catches, w.today);
    let m = w.scouting.film.catches.len();
    assert!(m <= n / 2 + 1, "{n} -> {m}");
}

#[test]
fn the_report_says_what_the_tape_gave_you() {
    use std::collections::HashSet;
    let mut w = nfl_world();
    let staff = readers::seat_staff(&w).unwrap();
    // A man nobody has seen: the first watch reads his ratings for the
    // first time, only those its snaps showed your eye.
    let fresh: Vec<u32> = pros(&w).into_iter().filter(|&id| readers::read(&w, staff, id).is_none()).collect();
    let mut said = String::new();
    let id = fresh
        .into_iter()
        .find(|&id| match session::open_player(&mut w, id, tape::Cut::ThirdDowns, session::Mode::Quick, None) {
            Ok(s) => {
                said = s;
                w.scouting.film.reports.last().unwrap().watched >= 20
            }
            Err(_) => false,
        })
        .expect("a man nobody has seen, with third downs on tape");
    let r = w.scouting.film.reports.last().unwrap().clone();
    let caught: HashSet<u8> = w.scouting.film.catches.iter().filter(|c| c.id == id).map(|c| c.attr).collect();
    assert!(!r.moved.is_empty(), "{said}");
    assert!(r.moved.iter().all(|m| m.1.is_none() && caught.contains(&m.0)), "{:?}", r.moved);
    assert!(said.contains(&format!("{} of his ratings read for the first time", r.moved.len())), "{said}");
    // The question's ratings first.
    let qa = r.ask.as_ref().unwrap().attrs.clone();
    let firsts: Vec<bool> = r.moved.iter().map(|m| qa.contains(&m.0)).collect();
    assert!(firsts.windows(2).all(|x| x[0] || !x[1]), "the question's ratings first: {:?}", r.moved);
    // A watch again: each rating it narrowed, its range before and after.
    w.advance_day();
    let said = session::open_player(&mut w, id, tape::Cut::ThirdDowns, session::Mode::Quick, None).unwrap();
    let r = w.scouting.film.reports.last().unwrap();
    let narrowed: Vec<_> = r.moved.iter().filter(|m| m.1.is_some()).collect();
    assert!(!narrowed.is_empty(), "{said}");
    for m in &narrowed {
        let b = m.1.unwrap();
        assert!(m.2[1] - m.2[0] < b[1] - b[0], "{m:?}");
    }
    assert!(said.contains("of your ratings of him narrowed"), "{said}");
}

// A tape played straight through asks no verdict (minor bug 312), but
// your read's answer to the question goes on the record, and three years
// on the look-back checks a yes or a no against what he became.
#[test]
fn a_tape_played_through_puts_your_read_on_the_record() {
    let mut w = nfl_world();
    let id = pros(&w)
        .into_iter()
        .find(|&id| session::open_player(&mut w, id, tape::Cut::BestOpponent, session::Mode::Full, None).is_ok())
        .expect("a player with tape");
    let said = session::run_through(&mut w).unwrap();
    let r = w.scouting.film.reports.last().unwrap().clone();
    assert_eq!(r.target, fm::Target::Player(id));
    let v = r.verdict.expect("your read's answer on the record");
    assert!(said.contains("On the record from your read"), "{said}");
    assert!(r.snaps.is_empty(), "no stills");
    let d = w.today.add(1100);
    fm::day(&mut w, d);
    let r = w.scouting.film.reports.iter().rev().find(|x| x.target == r.target && x.date == r.date).unwrap();
    assert_eq!(r.settled.is_some(), v < 2, "a yes or a no is checked three years on, not sure is not");
}

/// Minor bug 353: a portal player with no college snap had no film, and a
/// transfer's tape was his new team's. Every college team films its
/// games, so a transfer's tape is his last college team's until he plays
/// for his new one, and a college player who hasn't played a college
/// snap (a redshirt, a transfer who sat) is read off his high school tape.
#[test]
fn a_transfer_has_his_old_team_s_tape_and_a_redshirt_his_high_school_s() {
    use crate::world::records::{STAT_COUNT, SeasonRecord, Stat, StatSet};
    use sc::Kind;
    // Enough schools that a state has opponents of his school's size.
    let mut w = World::empty(WorldOptions { scale: 0.01, history_years: 0, ..Default::default() });
    for age in [15, 16, 17] {
        w.add_class_aged(age);
    }
    w.rebuild_rosters();
    // A high school player whose school's tape plays (his team and
    // opponents of his size in his state), made a redshirt at a college.
    let i = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && !w.people[i].player.position.is_specialist())
        .take(60)
        .find(|&i| tape::player_tape(&w, w.people[i].player.id).is_ok())
        .expect("a high school player with tape");
    let (h, id, pos) = (w.people[i].hs, w.people[i].player.id, w.people[i].player.position);
    let (a, b) = (0, 1);
    {
        let p = &mut w.people[i];
        p.stage = Stage::College;
        p.college = Some(b);
        p.college_snaps = 0;
        p.hs_lines.clear();
    }
    // No college snap and no high school line: nothing to watch.
    assert!(sc::own::film_cost(&w, id).is_err_and(|e| e.contains("college snap")));
    // His high school season is his tape, three games of his school's.
    let year = w.year as i16 - 1;
    let line = crate::world::hs_year::HsLine {
        year,
        school: h as u32,
        pos,
        games: 10,
        s: [0; crate::world::hs_year::HS_STAT_COUNT],
        listed: 0,
    };
    w.people[i].hs_lines.push(line);
    assert_eq!(tape::source(&w, i), Ok(tape::Source::OldSchool(h, year)));
    let (kind, _, _) = sc::own::film_cost(&w, id).expect("his high school tape");
    assert_eq!(kind, Kind::HsFilm);
    assert_eq!(session::film_kind(&w, i), Kind::HsFilm);
    assert_eq!(tape::sets(&w, i), 3);
    assert!(tape::source_words(&w, i).is_some_and(|s| s.contains("high school tape")));
    let t = tape::player_tape(&w, id).expect("his high school tape plays");
    assert!(!t.snaps.is_empty());
    assert!(t.games.iter().all(|g| g.label.starts_with(&format!("High school {year}, Wk "))), "{:?}", t.games[0].label);
    // From the stands it is tonight's college game: none to watch yet.
    assert!(tape::live_tape(&w, id).is_err());
    // A transfer: his snaps are at his old team, so the tape is theirs.
    let mut s = [0f32; STAT_COUNT];
    s[Stat::SnapsDef as usize] = 640.0;
    s[Stat::SnapsOff as usize] = 0.0;
    let r = SeasonRecord {
        id,
        year,
        division: w.programs[a].division,
        pos,
        program: a as u16,
        games: 12,
        footprint: 0,
        sos: 0.0,
        s: StatSet::from(s),
    };
    w.stats.by_player.entry(id).or_default().push(w.stats.seasons.len() as u32);
    w.stats.seasons.push(r);
    assert_eq!(tape::source(&w, i), Ok(tape::Source::Program(a)));
    let (kind, _, _) = sc::own::film_cost(&w, id).expect("his college tape");
    assert_eq!(kind, Kind::CollegeFilm);
    assert_eq!(session::film_kind(&w, i), Kind::CollegeFilm);
    assert_eq!(tape::sets(&w, i), session::TAPE_SETS);
    let words = tape::source_words(&w, i).unwrap_or_default();
    assert!(words.contains(w.program_name(a)), "{words}");
    // At his old team the tape is just his team's, as it always was.
    w.people[i].college = Some(a);
    assert_eq!(tape::source(&w, i), Ok(tape::Source::Program(a)));
    assert!(tape::source_words(&w, i).is_none());
    // Your own player always has tape: your staff films every practice,
    // whatever he has played (Cain 2026-11-08).
    let k = w.stats.by_player.get_mut(&id).unwrap();
    k.clear();
    w.people[i].hs_lines.clear();
    assert!(sc::own::film_cost(&w, id).is_err());
    let teaching = vec![12.0; crate::world::coach::GROUP_COUNT];
    let you: You = serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
    }))
    .unwrap();
    w.start_career(&you, Job::College(a), 7);
    let i = sc::place(&w, id).unwrap();
    assert!(session::is_ours(&w, id));
    assert_eq!(tape::source(&w, i), Ok(tape::Source::Program(a)));
    assert_eq!(sc::own::film_cost(&w, id).map(|x| x.0), Ok(Kind::CollegeFilm));
}

/// A kid who pops off another man's tape comes with a read (minor bug 379,
/// Cain 2026-11-12: he came with none, "0 idea of the attributes"; "keep
/// it 75"): a film look in his file under your name that reads every
/// rating film shows three quarters of the way in from the wide guess, and
/// one catch of your eye for each rating it caught of the man you watched,
/// on the ratings his position leans on most, sized so that your own read
/// of it lands three quarters of the way in from his wide guess to your
/// read of the other man's. One kid pops in the film room itself, the rest
/// from the same watch, half of them as from the stands.
#[test]
fn a_kid_off_the_tape_comes_with_a_read_at_three_quarters() {
    use crate::attributes::{ATTRIBUTE_COUNT, Attr};
    use crate::positions::weight;
    use crate::world::scouting::{Kind, file, yours};
    use crate::world::season::key_uniform;
    const { assert!(file::SIDE_SHARE == 0.75) };
    // A world with no history has no college tape, so the man you watch
    // and unseen pros stand in for kids nobody is recruiting, each with
    // two seasons of snaps behind him (film at its ordinary factor).
    fn stage(w: &mut World, id: u32) {
        let j = sc::place(w, id).unwrap();
        w.people[j].stage = Stage::College;
        w.people[j].stars = 0;
        w.people[j].college_snaps = 900;
    }
    let mut w = nfl_world();
    w.set_sandbox(true);
    let staff = readers::seat_staff(&w).unwrap();
    let you = readers::COACH + readers::you(&w).unwrap() as u32;
    // The man you came to see: a full tape of his.
    let fresh: Vec<u32> = pros(&w).into_iter().filter(|&id| readers::read(&w, staff, id).is_none()).collect();
    let on = (fresh.iter().copied())
        .find(|&id| session::open_player(&mut w, id, tape::Cut::BestOpponent, session::Mode::Full, None).is_ok())
        .expect("a player nobody has seen, with tape");
    let i = sc::place(&w, on).unwrap();
    let base = w.people[i].player.overall();
    let stands_in = |w: &World, id: u32| {
        sc::place(w, id).is_some_and(|j| {
            let p = &w.people[j];
            p.stage == Stage::Pro
                && id != on
                && !p.player.position.is_specialist()
                && p.player.overall() + 3.0 >= base
                && readers::read(w, staff, id).is_none()
        })
    };
    // One man on his snaps pops in the film room itself: his draw is under
    // the chance a whole cut-up gives (0.3).
    let d = w.today;
    let mut field: Vec<u32> =
        w.scouting.film.open.as_ref().unwrap().snaps.iter().flat_map(|sn| sn.others.iter().copied()).collect();
    field.sort_unstable();
    field.dedup();
    let through = (field.iter().copied())
        .find(|&id| {
            stands_in(&w, id)
                && key_uniform(w.options.seed as u64 ^ 0x9095 ^ (d.0 as u64) << 20, id as u64 ^ (on as u64) << 32)
                    < 0.25
        })
        .expect("a man on his snaps whose draw pops");
    stage(&mut w, on);
    stage(&mut w, through);
    let said = session::run_through(&mut w).unwrap();
    assert!(w.scouting.film.finds.iter().any(|f| f.id == through && f.on == on), "he popped in the film room: {said}");
    let report = w.scouting.film.reports.last().unwrap();
    assert!(report.caught.iter().any(|l| l.contains("first read of him")), "the report says so: {:?}", report.caught);
    let caught: Vec<fm::Catch> = w.scouting.film.catches.iter().filter(|c| c.id == on).copied().collect();
    let mut eyed: Vec<u8> = caught.iter().filter(|c| c.by == 0).map(|c| c.attr).collect();
    eyed.sort_unstable();
    eyed.dedup();
    assert!(eyed.len() >= 4, "your eye caught some of his ratings: {}", eyed.len());
    // More kids on the field with him, for the same watch.
    let kids: Vec<u32> = w.people.iter().map(|p| p.player.id).filter(|&id| stands_in(&w, id)).take(60).collect();
    assert!(kids.len() >= 20, "kids to pop: {}", kids.len());
    for &id in &kids {
        stage(&mut w, id);
    }
    let eye = yours::your_eye(&w).unwrap();
    let games = yours::cut_ups(&w, on).0;
    // Your read of the man you watched from this watch alone, the tightest
    // first: your eye's catches (not your analyst's) joined with a film
    // look a game on tape, or with the trip's look in person from the
    // stands.
    let wide_on = file::GUESS_SD * file::visibility(&w, i);
    let all = w.scouting.film.catches.clone();
    w.scouting.film.catches.retain(|c| c.id != on || c.by == 0);
    let his_read = |w: &World| {
        let sr = readers::read(w, staff, on).unwrap();
        let r = yours::own_read(w, staff, on, Some(&sr.2)).unwrap();
        let mut v: Vec<f64> = eyed.iter().map(|&k| r.attrs[k as usize].unwrap().1).collect();
        v.sort_by(f64::same_cmp);
        assert!(v.iter().all(|&g| g < wide_on));
        (v, r.looks)
    };
    let (gave_tape, looks) = his_read(&w);
    assert_eq!(looks, games, "a look a game");
    let tape_kind = w.scouting.dept.looks[&on][0].kind;
    w.scouting.dept.looks.get_mut(&on).unwrap()[0].kind = Kind::Game;
    for r in w.scouting.film.reports.iter_mut().filter(|r| r.target == fm::Target::Player(on)) {
        r.mode = session::Mode::Live;
    }
    let (gave_live, looks) = his_read(&w);
    assert_eq!(looks, 1, "the trip's look");
    w.scouting.dept.looks.get_mut(&on).unwrap()[0].kind = tape_kind;
    for r in w.scouting.film.reports.iter_mut().filter(|r| r.target == fm::Target::Player(on)) {
        r.mode = session::Mode::Full;
    }
    w.scouting.film.catches = all;
    let mut popped = vec![(through, false)];
    for (n, &id) in kids.iter().enumerate() {
        let live = n % 2 == 1;
        let gave = fm::finds::Watch { caught: &caught, games, live };
        if let Some(said) = fm::finds::pop(&mut w, on, &[id], session::CUT_SNAPS, eye, &gave) {
            assert!(said.contains("first read of him"), "{said}");
            popped.push((id, live));
        }
    }
    let from_stands = popped.iter().filter(|p| p.1).count();
    assert!(from_stands >= 1 && popped.len() - from_stands >= 2 && popped.len() <= kids.len(), "{popped:?}");
    for &(id, live) in &popped {
        let gave = if live { &gave_live } else { &gave_tape };
        let j = sc::place(&w, id).unwrap();
        let pos = w.people[j].player.position;
        let wide = file::GUESS_SD * file::visibility(&w, j);
        assert!(w.scouting.dept.my_players.iter().any(|f| f.id == id), "on My players");
        // His file: one look under your name, of another man's tape, and
        // a range on every rating today.
        let looks = &w.scouting.dept.looks[&id];
        assert_eq!(looks.len(), 1);
        assert_eq!((looks[0].who, looks[0].kind, looks[0].date), (you, Kind::SideFilm, w.today));
        let (rds, _, side) = readers::read(&w, staff, id).expect("a read of him today");
        assert!(side.attrs.iter().all(|a| a.range().is_some()), "a range on every rating");
        let me = rds.iter().position(|r| r.link == file::Link::You).expect("you read him");
        // Your own read: every rating, and one catch for each rating your
        // eye caught of the man you watched, on what his position leans on.
        let mine = yours::own_read(&w, staff, id, Some(&side)).expect("your own read");
        assert!(mine.attrs.iter().all(Option::is_some) && mine.looks == 1);
        let his: Vec<fm::Catch> = w.scouting.film.catches.iter().filter(|c| c.id == id).copied().collect();
        assert!(!his.is_empty() && his.len() <= eyed.len(), "{} catches from {} ratings", his.len(), eyed.len());
        assert!(his.iter().all(|c| c.by == 0 && c.key == 0 && c.game == 0 && c.lean > 0.0));
        let least = his.iter().map(|c| weight(pos, Attr::ALL[c.attr as usize])).fold(f64::MAX, f64::min);
        assert!(least > 0.0, "ratings his position plays with");
        let took: Vec<u8> = his.iter().map(|c| c.attr).collect();
        // For the measure: the look alone, then the same look at his own
        // tape (the world is put back after).
        w.scouting.film.catches.retain(|c| c.id != id);
        let bare = yours::own_read(&w, staff, id, Some(&side)).unwrap();
        w.scouting.dept.looks.get_mut(&id).unwrap()[0].kind = session::film_kind(&w, j);
        let (rds_o, _, full) = readers::read(&w, staff, id).unwrap();
        let without = yours::own_read(&w, staff, id, Some(&full)).unwrap();
        w.scouting.dept.looks.get_mut(&id).unwrap()[0].kind = Kind::SideFilm;
        w.scouting.film.catches.extend(his.iter().copied());
        let me_o = rds_o.iter().position(|r| r.link == file::Link::You).unwrap();
        let mut seen = 0;
        for k in 0..ATTRIBUTE_COUNT {
            let (Some(s), Some(f)) = (side.per_reader[me][k], full.per_reader[me_o][k]) else {
                assert_eq!(side.per_reader[me][k].is_some(), full.per_reader[me_o][k].is_some());
                continue;
            };
            seen += 1;
            // Three quarters of the way in from the wide guess, never
            // tighter than his own tape (to a thousandth: the file's
            // `MIX_SD` is rounded to four places).
            let want = f.1 + (1.0 - file::SIDE_SHARE) * (wide - f.1).max(0.0);
            assert!((s.1 - want).abs() < 1e-3, "{:?}: {} against {want} (his own tape {})", Attr::ALL[k], s.1, f.1);
            assert!(s.1 >= f.1);
        }
        assert!(seen >= 20, "film shows most of him: {seen}");
        // Where he could get to: the same three quarters of the way in
        // from no look at all, so less sure than from his own tape.
        let unseen = (3.0 + 7.0 * crate::development::potential_plasticity(w.people[j].player.age)) * 1.6 * wide
            / file::GUESS_SD;
        let want = full.ceiling.1 + (1.0 - file::SIDE_SHARE) * (unseen - full.ceiling.1);
        assert!(unseen > full.ceiling.1 && (side.ceiling.1 - want).abs() < 1e-3, "{} against {want}", side.ceiling.1);
        // No character read from a tape you watched for someone else.
        assert!(side.traits.iter().all(|t| !t.seen) && full.traits.iter().any(|t| t.seen));
        // The ratings his look shows, heaviest at his position first, take
        // the other man's ratings, tightest first: your read of each lands
        // three quarters of the way in from his wide guess to your read of
        // the other man's.
        let mut order: Vec<Attr> = (Attr::ALL.iter().copied())
            .filter(|&a| weight(pos, a) > 0.0 && side.per_reader[me][a.index()].is_some())
            .collect();
        order.sort_by(|a, b| weight(pos, *b).same_cmp(&weight(pos, *a)).then(a.index().cmp(&b.index())));
        let mut landed = 0;
        for (a, &theirs) in order.iter().zip(gave) {
            let k = a.index();
            if !took.contains(&(k as u8)) {
                continue;
            }
            landed += 1;
            let want = theirs + (1.0 - file::SIDE_SHARE) * (wide - theirs).max(0.0);
            let got = mine.attrs[k].unwrap().1;
            assert!((got - want).abs() < 1e-3, "{a:?}: {got} against {want} (the other man's {theirs})");
            // It narrows your read of the rating, the look alone less.
            assert!(got < bare.attrs[k].unwrap().1 - 1e-6, "{a:?}");
        }
        assert_eq!(landed, his.len(), "every catch on a rating in its turn");
        // What your eye didn't catch reads as the look alone does.
        for k in (0..ATTRIBUTE_COUNT).filter(|k| !took.contains(&(*k as u8))) {
            assert_eq!(mine.attrs[k].unwrap().1, bare.attrs[k].unwrap().1, "{:?}", Attr::ALL[k]);
        }
        let mean = |r: &yours::OwnRead, ks: &[u8]| {
            ks.iter().map(|&k| r.attrs[k as usize].unwrap().1).sum::<f64>() / ks.len().max(1) as f64
        };
        eprintln!(
            "{:?} off the {}: wide guess {wide:.1}; your look's read {:.1} (his own tape {:.1}); your own read on the {} ratings caught {:.1} (the look alone {:.1}, his own tape's look {:.1})",
            pos,
            if id == through {
                "tape, in the film room"
            } else if live {
                "stands"
            } else {
                "tape"
            },
            (0..ATTRIBUTE_COUNT).filter_map(|k| side.per_reader[me][k]).map(|x| x.1).sum::<f64>() / seen as f64,
            (0..ATTRIBUTE_COUNT).filter_map(|k| full.per_reader[me_o][k]).map(|x| x.1).sum::<f64>() / seen as f64,
            took.len(),
            mean(&mine, &took),
            mean(&bare, &took),
            mean(&without, &took),
        );
    }
    eprintln!(
        "the man you watched ({games} games): wide guess {wide_on:.1}; your own read on the {} ratings caught {:.1} on tape, {:.1} from the stands",
        eyed.len(),
        gave_tape.iter().sum::<f64>() / gave_tape.len() as f64,
        gave_live.iter().sum::<f64>() / gave_live.len() as f64
    );
    // A kid pops once: he is on My players now.
    let ids: Vec<u32> = popped.iter().map(|p| p.0).collect();
    let gave = fm::finds::Watch { caught: &caught, games, live: false };
    assert!(fm::finds::pop(&mut w, on, &ids, session::CUT_SNAPS, eye, &gave).is_none());
}

/// Cain 2026-11-15: all of a high school tight end's tape and his catching
/// still read as a wide guess, as his record had four catches (a skill his
/// role barely tested on the record stays unseen on film, SK3). The tape
/// you watched is what you saw: once you have watched him on 60 snaps of a
/// role, your film reads its skills in your staff's file, as his record
/// would, and before then the rating's card says why it is wide and what
/// would narrow it. A lineman's or tight end's block on a man at the second
/// level shows his blocking in space. His record counts his routes from his
/// snaps on pass plays (Cain 2026-11-15), so a starter's record reads his
/// hands and a backup's barely tests them.
#[test]
fn your_own_tape_reads_what_his_record_barely_tested() {
    use crate::attributes::Attr;
    use crate::positions::Position as P;
    use crate::world::hs_year::HsStat as H;
    use crate::world::scouting::{footage, yours};
    let mut w = World::empty(WorldOptions { scale: 0.01, history_years: 0, ..Default::default() });
    for age in [15, 16, 17] {
        w.add_class_aged(age);
    }
    w.rebuild_rosters();
    let teaching = vec![12.0; crate::world::coach::GROUP_COUNT];
    let you: You = serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
    }))
    .unwrap();
    w.start_career(&you, Job::College(0), 7);
    let staff = readers::seat_staff(&w).unwrap();
    let i = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].player.position == P::TE)
        // A school with men to spare: the smallest can't dress a team once
        // one of theirs is hurt, and then there is no film of him.
        .filter(|&i| w.high_schools[w.people[i].hs].roster.len() >= 40)
        .take(80)
        .find(|&i| tape::player_tape(&w, w.people[i].player.id).is_ok())
        .expect("a high school tight end with tape");
    let (h, id) = (w.people[i].hs, w.people[i].player.id);
    // A starting tight end with four catches on 500 offensive snaps ran a
    // route on most of his pass plays (Cain 2026-11-15): his record reads
    // his routes and hands.
    let mut s = [0i16; crate::world::hs_year::HS_STAT_COUNT];
    s[H::SnapsOff as usize] = 500;
    s[H::Rec as usize] = 4;
    let year = w.year as i16 - 1;
    let line = |s| vec![crate::world::hs_year::HsLine { year, school: h as u32, pos: P::TE, games: 10, s, listed: 0 }];
    w.people[i].hs_lines = line(s);
    let f = footage::footage(&w, i);
    let routes = f.role[footage::ROUTES];
    // About 150 at the high school average share (0.42); his school's own
    // share moves it.
    assert!((footage::ROLE_MIN..=300.0).contains(&routes), "routes from his pass snaps, not 24: {routes}");
    assert!(footage::role_seen(&f, Attr::Catching, P::TE), "his record tested his hands");
    // A backup with one catch on 60 snaps: about 18 routes on his record.
    s[H::SnapsOff as usize] = 60;
    s[H::Rec as usize] = 1;
    w.people[i].hs_lines = line(s);
    let f = footage::footage(&w, i);
    assert!(f.role[footage::ROUTES] < footage::ROLE_MIN, "his record barely tested his routes");
    let (catching, blocking) = (Attr::Catching.index(), Attr::RunBlocking.index());
    // One watch: his catching is still a guess, and its card says why.
    session::open_player(&mut w, id, tape::Cut::BestOpponent, session::Mode::Full, None).unwrap();
    session::run_through(&mut w).unwrap();
    let watched = fm::roles_watched(&w, id, P::TE)[footage::ROUTES];
    let (_, _, file) = readers::read(&w, staff, id).expect("your look in his file");
    if (watched as f64) < footage::ROLE_MIN {
        assert!(file.attrs[catching].guess, "under 60 routes watched: still a guess");
        let why = footage::why_guess(&w, i, Attr::Catching).expect("why it is wide");
        assert!(why.contains("60 snaps") && why.contains(&format!("{watched} so far")), "{why}");
    }
    assert!(!file.attrs[blocking].guess, "what his record tested reads on film");
    // More of his tape: once you have watched him on 60 routes, your film
    // reads his hands in your staff's file, and the card has nothing to
    // explain. A cut-up watched again pulls the snaps you haven't seen
    // first, then his next games, so the watching goes round the cut-ups
    // (three rounds at most) until he has run 60 routes on it: how many a
    // round shows moves with the engine's calls.
    for cut in tape::Cut::ALL.into_iter().cycle().take(3 * tape::Cut::ALL.len()) {
        if fm::roles_watched(&w, id, P::TE)[footage::ROUTES] as f64 >= footage::ROLE_MIN {
            break;
        }
        w.advance_day();
        if session::open_player(&mut w, id, cut, session::Mode::Full, None).is_ok() {
            session::run_through(&mut w).unwrap();
        }
    }
    let watched = fm::roles_watched(&w, id, P::TE)[footage::ROUTES];
    assert!(watched as f64 >= footage::ROLE_MIN, "{watched} routes watched");
    let (_, _, file) = readers::read(&w, staff, id).unwrap();
    let c = &file.attrs[catching];
    assert!(c.seen && !c.guess, "your tape reads his hands: {c:?}");
    assert!(c.sd < sc::file::GUESS_SD * sc::file::visibility(&w, i), "narrower than the guess: {c:?}");
    assert!(!footage::role_seen(&f, Attr::Catching, P::TE), "his record alone still can't read it");
    // The scouting file's tape line says your film reads it.
    let lines = footage::reasons(&f, P::TE, false, false, &fm::roles_watched(&w, id, P::TE));
    assert!(lines.iter().any(|l| l.contains("the film you watched shows it")), "{lines:?}");
    // Your own read has it too.
    let own = yours::own_read(&w, staff, id, None).unwrap();
    assert!(own.attrs[catching].is_some_and(|x| x.1 < c.sd + 2.0), "{:?} vs {c:?}", own.attrs[catching]);
    // The snaps are counted once a man.
    let counted: usize = w.scouting.film.roles.iter().filter(|r| r.id == id).count();
    assert_eq!(counted, 1, "one row a man");
    // Film never shows communication: the card names what does.
    let why = footage::why_guess(&w, i, Attr::Communication).expect("communication is a guess");
    assert!(why.contains("interview"), "{why}");
    // Blocking in space on a lineman's or tight end's tape.
    let nfl = nfl_world();
    let shows = pros(&nfl)
        .into_iter()
        .filter(|&id| matches!(nfl.people[sc::place(&nfl, id).unwrap()].player.position, P::TE | P::OT | P::IOL))
        .any(|id| {
            tape::player_tape(&nfl, id)
                .is_ok_and(|t| t.snaps.iter().any(|sn| sn.cues.iter().any(|c| c.0 == Attr::BlockingInSpace)))
        });
    assert!(shows, "a block at the second level shows his blocking in space");
}

/// Your eye catches the men around him too (Cain 2026-12-13, "yes to
/// both"): his teammates and the men on the other side, on the snaps you
/// watched, each on what the snap tests of his own job and less often
/// than the man you watch (`session::AROUND_SHARE`: the man he faced
/// half as often, the men at the ball a quarter, the rest of the field a
/// tenth), and each with a look from this tape in his file.
#[test]
fn your_eye_catches_the_men_around_him_less_often_than_him() {
    use crate::world::scouting::{Kind, yours};
    let mut w = nfl_world();
    let staff = readers::seat_staff(&w).unwrap();
    let you = readers::COACH + readers::you(&w).unwrap() as u32;
    let on = pros(&w)
        .into_iter()
        .find(|&id| session::open_player(&mut w, id, tape::Cut::BestOpponent, session::Mode::Full, None).is_ok())
        .expect("a player with tape");
    let s = w.scouting.film.open.clone().unwrap();
    assert!(
        s.snaps.iter().all(|sn| sn.around.len() >= 15 && sn.around.iter().all(|m| m.id != on)),
        "the men around him on every snap: {:?}",
        s.snaps.iter().map(|sn| sn.around.len()).collect::<Vec<_>>()
    );
    assert!(s.snaps.iter().any(|sn| sn.around.iter().any(|m| m.near == tape::NEAR_FACED)), "the man he faced");
    let before: Vec<(u32, bool)> = {
        let mut v: Vec<(u32, bool)> = s.snaps.iter().flat_map(|sn| sn.around.iter().map(|m| (m.id, m.foe))).collect();
        v.sort_unstable();
        v.dedup();
        v
    };
    let said = session::run_through(&mut w).unwrap();
    let s = {
        let mut s = s;
        // The snaps the run-through played (all of them, hours allowing).
        let r = w.scouting.film.reports.last().unwrap();
        s.snaps.truncate(r.watched as usize);
        s
    };
    // How often your eye caught each kind of man, per rating his job
    // showed on a snap you watched.
    let catches = w.scouting.film.catches.clone();
    let mut tries = [0usize; 3];
    let mut got = [0usize; 3];
    for sn in &s.snaps {
        for m in &sn.around {
            tries[m.near as usize] += m.cues.len();
        }
    }
    // Each catch counts where it was caught: the snap its key names, since
    // the same man is the one he faced on one snap and the field on another.
    for c in catches.iter().filter(|c| c.id != on && c.key != 0) {
        let k = (s.snaps.iter())
            .filter(|sn| session::snap_key(&w, &s, sn) == c.key)
            .find_map(|sn| {
                sn.around.iter().find(|m| m.id == c.id && m.cues.iter().any(|a| a.index() == c.attr as usize))
            })
            .map(|m| m.near as usize);
        if let Some(k) = k {
            got[k] += 1;
        }
    }
    let his_tries: usize = s.snaps.iter().map(|sn| sn.cues.len()).sum();
    let his = catches.iter().filter(|c| c.id == on && c.by == 0 && c.sd < 8.0).count();
    let rate = |k: usize| got[k] as f64 / tries[k].max(1) as f64;
    let his_rate = his as f64 / his_tries.max(1) as f64;
    assert!(
        rate(2) < rate(0) && rate(0) < his_rate && rate(1) < his_rate,
        "faced {:.3}, at the ball {:.3}, the field {:.3}, him {his_rate:.3}",
        rate(0),
        rate(1),
        rate(2)
    );
    assert!(rate(2) > 0.0 && rate(2) < 0.2 * his_rate, "the field a glance: {:.3} against {his_rate:.3}", rate(2));
    // Teammates and the other side, each with a look of another man's tape
    // under your name today, a read of him, and no lead and no find.
    let men: Vec<(u32, bool)> =
        before.iter().copied().filter(|m| catches.iter().any(|c| c.id == m.0 && c.key != 0)).collect();
    let foes = men.iter().filter(|m| m.1).count();
    assert!(foes >= 5 && men.len() - foes >= 5, "{foes} of theirs, {} of his", men.len() - foes);
    for &(id, _) in &men {
        let looks = &w.scouting.dept.looks[&id];
        assert!(looks.iter().any(|l| (l.who, l.kind, l.date) == (you, Kind::SideFilm, w.today)), "{looks:?}");
        let (_, _, side) = readers::read(&w, staff, id).expect("a read of him");
        assert!(yours::own_read(&w, staff, id, Some(&side)).is_some(), "your own read of him");
        assert!(
            w.scouting.dept.my_players.iter().all(|f| f.id != id) || w.scouting.film.finds.iter().any(|f| f.id == id)
        );
    }
    let r = w.scouting.film.reports.last().unwrap();
    let line = format!("{} of his teammates and {foes} on the other side", men.len() - foes);
    assert!(r.caught.iter().any(|l| l.contains(&line)), "{:?}", r.caught);
    assert!(said.contains("Saved to his file"), "{said}");
}

/// Your own players are no find (the find pool left them in): a man on
/// your own roster who would pop off a teammate's tape doesn't, and the
/// same man on another team's roster does.
#[test]
fn your_own_player_never_pops_off_the_tape() {
    use crate::world::season::key_uniform;
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let fbs: Vec<usize> =
        (0..w.programs.len()).filter(|&p| w.programs[p].division == crate::world::data::Division::FBS).collect();
    let (p, other) = (fbs[0], fbs[1]);
    w.start_career(&crate::tests::legacy::you(), Job::College(p), 7);
    // A world with no history has no college players: pros stand in for
    // your roster, at your school.
    let mine: Vec<u32> = (w.people.iter())
        .filter(|x| x.stage == Stage::Pro && !x.player.position.is_specialist())
        .map(|x| x.player.id)
        .take(40)
        .collect();
    for &id in &mine {
        let j = sc::place(&w, id).unwrap();
        w.people[j].stage = Stage::College;
        w.people[j].college = Some(p);
    }
    let on = mine[0];
    let d = w.today;
    let draw = |w: &World, id: u32| {
        key_uniform(w.options.seed as u64 ^ 0x9095 ^ (d.0 as u64) << 20, id as u64 ^ (on as u64) << 32) < 0.3
    };
    let kid = mine[1..].iter().copied().find(|&id| draw(&w, id)).expect("a teammate whose draw pops");
    let (ki, oi) = (sc::place(&w, kid).unwrap(), sc::place(&w, on).unwrap());
    w.people[ki].stars = 0;
    w.people[ki].player.attributes = w.people[oi].player.attributes;
    w.people[ki].player.position = w.people[oi].player.position;
    let gave = fm::finds::Watch { caught: &[], games: 1, live: false };
    assert!(session::is_ours(&w, kid));
    assert!(fm::finds::pop(&mut w, on, &[kid], session::CUT_SNAPS, 20.0, &gave).is_none(), "yours is no find");
    w.people[ki].college = Some(other);
    assert!(fm::finds::pop(&mut w, on, &[kid], session::CUT_SNAPS, 20.0, &gave).is_some(), "another team's is");
}

/// His unit's read is the fresh one whenever it is asked for (2026-12-22):
/// it was kept for the day on each thread, so once a man left the roster or
/// changed, a thread that had read the unit that morning gave the old
/// answer and one that hadn't gave the new one, and a seed could build
/// another world.
#[test]
fn a_units_read_is_the_same_on_every_thread() {
    use crate::world::coach::Group;
    use crate::world::scouting::footage::unit_rel;
    let mut w = crate::tests::legacy::seat("college");
    // Two schools of one conference, with two quarterbacks each.
    let c = readers::seat_staff(&w).map(|s| if let readers::Staff::Program(c) = s { c } else { 0 }).unwrap();
    let d = (0..w.programs.len())
        .find(|&d| {
            let (a, b) = (&w.programs[c], &w.programs[d]);
            d != c && a.conference == b.conference && a.division == b.division && b.plays(w.year)
        })
        .expect("a school in his conference");
    let men: Vec<usize> =
        (0..w.people.len()).filter(|&i| Group::of(w.people[i].player.position) == Group::QB).take(4).collect();
    assert_eq!(men.len(), 4, "four quarterbacks");
    w.programs[c].roster = men[..2].to_vec();
    w.programs[d].roster = men[2..].to_vec();
    // The same question on this thread, which has read it, and a new one.
    let both = |w: &World| {
        let here = unit_rel(w, c, Group::QB, 1);
        let there = std::thread::scope(|s| s.spawn(|| unit_rel(w, c, Group::QB, 1)).join().unwrap());
        (here, there)
    };
    let (morning, there) = both(&w);
    assert_eq!(morning.same_bits(), there.same_bits());
    let best = |w: &World| {
        let q = w.programs[c].roster.iter().copied();
        q.max_by(|&a, &b| w.people[a].player.overall().same_cmp(&w.people[b].player.overall())).unwrap()
    };
    // The same day, both change, and nobody else does.
    for &i in &men[..2] {
        for a in crate::attributes::Attr::ALL {
            let v = w.people[i].player.attributes.get(a);
            w.people[i].player.attributes.set(a, (v - 10.0).max(1.0));
        }
    }
    let (here, there) = both(&w);
    assert_ne!(there.same_bits(), morning.same_bits(), "weaker quarterbacks move the read");
    assert_eq!(here.same_bits(), there.same_bits(), "both threads read them as they are now");
    // And the best one leaves the roster: no one on the people list changed.
    let i = best(&w);
    w.programs[c].roster.retain(|&k| k != i);
    let (gone_here, gone_there) = both(&w);
    assert_ne!(gone_there.same_bits(), there.same_bits(), "his leaving moves the read");
    assert_eq!(gone_here.same_bits(), gone_there.same_bits(), "both threads read the roster as it is now");
}
