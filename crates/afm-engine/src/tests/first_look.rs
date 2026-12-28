//! The call sets the passer's read (Gen 2 decision D06, `game::first_look`):
//! who he looks at first is on the card before the snap, a better man changes
//! places and never the play's order, a name on the call is kept, and a man
//! fed all day draws a second one who takes something away.

use crate::attributes::Attr;
use crate::game::OffScheme;
use crate::game::first_look::{self, Look, LookWhy, Tag, sheet_card};
use crate::game::flow::{quick_game, snap_with_two_on, trace_snap_opt};
use crate::game::live::{Ask, Input, LiveGame, LookHow, Params, Settings, StopMode, TossChoice};
use crate::game::playbook::*;
use crate::game::roster::{Depth, GameTeam, depth_chart};
use crate::game::synthetic::{synthetic_league, synthetic_team};
use crate::game::{GameSetup, PlayType};
use crate::player::Level;
use crate::positions::Position;
use crate::same::Same;

fn concept(name: &str) -> usize {
    (0..PASS_CONCEPTS.len()).find(|&k| pass_concept(k).name == name).unwrap()
}

fn gun() -> Formation {
    Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0)
}

fn call(i: usize, look: Option<Look>) -> OffCall {
    OffCall { look, ..OffCall::new(gun(), PlayKind::Pass(i), 1.0, false) }
}

/// Every pass a passer reads in order.
fn read_plays() -> Vec<usize> {
    (0..PASS_CONCEPTS.len()).filter(|&k| first_look::has_reads(pass_concept(k))).collect()
}

fn chart_of(t: &GameTeam) -> Depth {
    depth_chart(t, 99.0)
}

/// The receivers of a team by how the feed reads them, the best first.
fn receivers(t: &GameTeam, level: Level) -> Vec<u32> {
    let refs = crate::game::scrimmage::feed_refs(t.league.as_deref());
    let mut v: Vec<(f64, u32)> = t
        .players
        .iter()
        .filter(|p| p.position == Position::WR)
        .map(|p| (crate::game::scrimmage::receiving_read(level, p, refs), p.id))
        .collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    v.into_iter().map(|x| x.1).collect()
}

/// The card is the truth: over whole games the passer looks first at
/// somebody the call doesn't say on fewer than 6 of 100 dropbacks, and each
/// time the log says why. Before this lane it was 43 of 100.
#[test]
fn he_looks_first_where_the_call_says() {
    let teams = synthetic_league(Level::NFL, 8, 26);
    let (mut looks, mut off_card) = (0, 0);
    for g in 0..24u64 {
        let (a, b) = (g as usize % 8, (g as usize * 3 + 1) % 8);
        if a == b {
            continue;
        }
        for r in &quick_game(&teams[a], &teams[b], Level::NFL, 9_100 + g).stats.plays {
            let Some(l) = r.first_look.as_deref() else { continue };
            looks += 1;
            if !l.as_called() {
                off_card += 1;
                assert!(
                    !matches!(l.why, LookWhy::Card | LookWhy::Tag(_)),
                    "looked at {} first, not {}, and nothing says why: {}",
                    l.man,
                    l.card,
                    r.call
                );
            }
        }
    }
    assert!(looks > 1_000, "{looks} dropbacks read in order");
    let share = 100.0 * off_card as f64 / looks as f64;
    println!("{share:.1} of 100 dropbacks started off the card ({looks})");
    // 5.8 of 100 over 2,176 NFL games (`match_check nfl 2176 11`,
    // `AFM_LOOKS=1`); these 24 games give or take 1.3 around that.
    assert!(share < 7.5, "{share:.1} of 100 dropbacks started somewhere else");
}

/// A better receiver takes the place the play looks at first more often, and
/// the play reads the same places in the same order whoever stands in them.
#[test]
fn a_better_man_changes_places_and_never_the_order() {
    let level = Level::NFL;
    let mut t = synthetic_team("A", level, 0.0, OffScheme::WestCoast, 11);
    let depth = chart_of(&t);
    let routes = |t: &GameTeam, i: usize| {
        let c = sheet_card(t, &depth, level, &gun(), i, None).unwrap();
        c.order.iter().map(|m| m.route).collect::<Vec<_>>()
    };
    let best = depth.list(Position::WR)[0];
    // Two receivers as good, so nobody has a claim on the first place.
    let twin = t.players[best].clone();
    for &k in &depth.list(Position::WR)[1..3] {
        let id = t.players[k].id;
        t.players[k] = crate::game::GamePlayer { id, ..twin.clone() };
    }
    let mut star = t.clone();
    for a in [Attr::Catching, Attr::RouteRunning, Attr::Release, Attr::ContestedCatch] {
        let v = star.players[best].attrs.get(a);
        star.players[best].attrs.set(a, v + 12.0);
    }
    let firsts = |t: &GameTeam| {
        let id = t.players[best].id;
        let mut n = 0;
        for i in read_plays() {
            for s in 0..12 {
                let r = trace_snap_opt(t, t, level, call(i, None), four(), 35.0, 700 + s, false);
                n += r.first_look.is_some_and(|l| l.card == id) as usize;
            }
        }
        n
    };
    for i in read_plays() {
        assert_eq!(routes(&t, i), routes(&star, i), "{}: the order moved", pass_concept(i).name);
    }
    let (plain, better) = (firsts(&t), firsts(&star));
    println!("first on the card {plain} times as one of three, {better} once he is better");
    assert!(better as f64 > 1.15 * plain as f64, "{plain} to {better}");
}

/// A star tight end is read first on the plays that look at a receiver first,
/// more often than not, on the sheet and on the snap; an ordinary one never.
#[test]
fn a_great_tight_end_is_looked_at_first() {
    let level = Level::NFL;
    let mut t = synthetic_team("A", level, 0.0, OffScheme::WestCoast, 11);
    let depth = chart_of(&t);
    let te = depth.list(Position::TE)[0];
    let id = t.players[te].id;
    let plays: Vec<usize> =
        read_plays().into_iter().filter(|&i| turned(i).is_some() && pass_concept(i).reads[0] != ORole::TE).collect();
    assert_eq!(plays.len(), 13);
    let firsts = |t: &GameTeam| {
        let sheet = plays.iter().filter(|&&i| sheet_card(t, &depth, level, &gun(), i, None).unwrap().order[0].id == id);
        let mut n = 0;
        for &i in &plays {
            for s in 0..40 {
                let r = trace_snap_opt(t, t, level, call(i, None), four(), 35.0, 900 + s, false);
                n += r.first_look.is_some_and(|l| l.card == id) as usize;
            }
        }
        (sheet.count(), n)
    };
    for a in [Attr::Catching, Attr::RouteRunning] {
        let v = t.players[te].attrs.get(a);
        t.players[te].attrs.set(a, v - 15.0);
    }
    let plain = firsts(&t);
    for a in [Attr::Catching, Attr::RouteRunning, Attr::Release, Attr::ContestedCatch, Attr::BallTracking] {
        t.players[te].attrs.set(a, 99.0);
    }
    let great = firsts(&t);
    println!("first on (sheets, snaps) {plain:?} as an ordinary tight end, {great:?} as a great one");
    assert_eq!(plain, (0, 0), "an ordinary tight end is never read first on them");
    assert_eq!(great.0, plays.len(), "the sheet names him first on all of them");
    assert!(2 * great.1 > 40 * plays.len(), "first on {} of {} snaps", great.1, 40 * plays.len());
}

/// The defense expects the ball to go to the man looked at first on more
/// than half of today's dropbacks, and is surer the more it is him.
#[test]
fn a_man_fed_all_day_is_expected() {
    use crate::game::calling::Memory;
    use crate::game::repeat::{Seen, expected};
    let t = synthetic_team("A", Level::NFL, 0.0, OffScheme::WestCoast, 11);
    let mut c = t.staff.defense;
    c.reading = 20.0;
    let day = |his: usize, all: usize| {
        let mut m = Memory::default();
        for k in 0..all {
            m.opp_pass_log.push(Seen { first: Some(if k < his { 7 } else { (k % 4) as u16 }), ..Seen::default() });
        }
        m
    };
    assert_eq!(expected(&day(9, 9), &c), None, "nine dropbacks say nothing yet");
    assert_eq!(expected(&day(10, 20), &c), None, "half of them is a star's day");
    let sure = |his| expected(&day(his, 20), &c).unwrap();
    assert_eq!(sure(20), (7, 1.0));
    assert!((sure(15).1 - 0.5).abs() < 1e-9);
    c.reading = 0.0;
    assert!(expected(&day(16, 20), &c).is_none_or(|x| x.1 < 0.5), "a poor reader is slow to see it");
}

fn four() -> DefCall {
    DefCall::new(DefPersonnel::Nickel, Coverage::Cover3, Pressure::Four)
}

/// A name on the call is kept: he is the man looked at first unless a reason
/// on the log says otherwise, and the menu's words hold for every man in it.
#[test]
fn a_name_on_the_call_is_kept() {
    let level = Level::NFL;
    let t = synthetic_team("A", level, 0.0, OffScheme::WestCoast, 31);
    let b = synthetic_team("B", level, 0.0, OffScheme::WestCoast, 32);
    let depth = chart_of(&t);
    let (mut n, mut kept) = (0, 0);
    for (pos, men) in [(Position::WR, 3), (Position::TE, 1), (Position::RB, 1)] {
        for &k in &depth.list(pos)[..men] {
            let id = t.players[k].id;
            for i in read_plays() {
                let card = sheet_card(&t, &depth, level, &gun(), i, Some(Look::at(id, Tag::You))).unwrap();
                if !card.named {
                    continue;
                }
                assert_eq!(card.order[0].id, id, "{}: the card has another man first", pass_concept(i).name);
                for s in 0..4 {
                    let r =
                        trace_snap_opt(&t, &b, level, call(i, Some(Look::at(id, Tag::You))), four(), 35.0, s, false);
                    let Some(l) = r.first_look.as_deref() else { continue };
                    n += 1;
                    if l.man == id {
                        kept += 1;
                    } else {
                        assert!(
                            matches!(l.why, LookWhy::Covered(_) | LookWhy::Checked(_) | LookWhy::Alone | LookWhy::Hot),
                            "{}: named {id}, looked at {} ({:?})",
                            pass_concept(i).name,
                            l.man,
                            l.why
                        );
                    }
                }
            }
        }
    }
    println!("kept {kept} of {n}");
    assert!(n > 200 && kept as f64 > 0.85 * n as f64, "kept {kept} of {n}");
}

/// The card before the snap is the play after it: every pass you call live,
/// plain or with a name on it, starts at the man its card had first.
#[test]
fn the_card_you_see_is_the_play_you_get() {
    let level = Level::NFL;
    let home = synthetic_team("Home", level, 0.0, OffScheme::WestCoast, 51);
    let away = synthetic_team("Away", level, 0.0, OffScheme::SpreadOption, 52);
    let mut said: Vec<(u32, bool)> = Vec::new();
    let mut seen = 0;
    for seed in 0..3u64 {
        let setup = GameSetup::new(&home, &away, level, 60 + seed);
        let settings = Settings { stop: StopMode::EverySnap, ..Settings::default() };
        let mut live = LiveGame::new(home.clone(), away.clone(), Params::of(&setup), 0, settings);
        let mut step = live.run();
        said.clear();
        let mut n = 0;
        while let Some(p) = step.pending.clone() {
            n += 1;
            assert!(n < 2_000);
            let input = match p.ask {
                Ask::Toss => Input::Toss(TossChoice::Receive),
                Ask::Snap if p.staff_fourth.is_none() && !p.off_options.is_empty() => {
                    // Every other time the last man in the menu who can be
                    // named, else the call as drawn.
                    let calls: Vec<OffCall> = p.staff_off.into_iter().chain(p.off_options.iter().copied()).collect();
                    let k = (0..calls.len()).find(|&k| p.cards[k].reads).unwrap_or(0);
                    let mut c = calls[k];
                    let name = p.cards[k].men.iter().rfind(|m| !matches!(m.how, LookHow::Out | LookHow::NoRoute));
                    let first = match name.filter(|_| n % 2 == 0 && p.cards[k].reads) {
                        Some(m) => {
                            c.look = Some(Look::at(m.id, Tag::You));
                            m.order.first()
                        }
                        None => p.cards[k].order.first(),
                    };
                    if let Some(m) = first.filter(|_| p.cards[k].reads) {
                        said.push((m.id, c.look.is_some()));
                    }
                    Input::Call { fourth: None, offense: Some(c), defense: None }
                }
                _ => Input::Staff,
            };
            step = live.answer(input);
        }
        // The calls that came off as called, in order: a check at the line
        // and a foul before the snap have no look to compare.
        let mut at = said.iter();
        for r in step.result.stats.plays.iter().filter(|r| r.offense == 0 && r.yours != 0) {
            let Some(l) = r.first_look.as_deref().filter(|l| !matches!(l.why, LookWhy::Checked(_))) else { continue };
            if at.any(|m| m.0 == l.card) {
                seen += 1;
            }
        }
        let mine =
            step.result.stats.plays.iter().filter(|r| r.offense == 0 && r.yours != 0 && r.first_look.is_some()).count();
        println!("game {seed}: {} cards, {mine} plays", said.len());
        assert!(mine > 15);
    }
    assert!(seen > 60, "{seen} plays started where the card said");
}

/// A second man takes the ball away from the first: the same receiver on the
/// same calls is thrown to less and a throw to him earns less.
#[test]
fn a_second_man_takes_something_away() {
    let level = Level::NFL;
    let teams = synthetic_league(level, 8, 41);
    let plays = ["curl-flat", "Y-cross", "dagger", "mesh", "smash"].map(concept);
    // Alone and with two on him: throws, throws at him, what those earn.
    let mut sums = [[0.0f64; 3]; 2];
    for seed in 0..2_400u64 {
        let (a, b) = (seed as usize % 8, (seed as usize + 3) % 8);
        let man = receivers(&teams[a], level)[0];
        let c = call(plays[seed as usize % plays.len()], None);
        for cov in [Coverage::Cover1, Coverage::Cover3] {
            let d = DefCall::new(DefPersonnel::Nickel, cov, Pressure::Four);
            let two = snap_with_two_on(&teams[a], &teams[b], level, c, d, man, seed);
            // A pass that keeps him in to block has nobody to double.
            if two.first_look.as_deref().is_none_or(|l| l.doubled != man) {
                continue;
            }
            let one = trace_snap_opt(&teams[a], &teams[b], level, c, d, 35.0, seed, false);
            for (s, r) in sums.iter_mut().zip([&one, &two]) {
                if r.kind != PlayType::Pass || r.target.is_none() {
                    continue;
                }
                s[0] += 1.0;
                if r.target == Some(man) {
                    s[1] += 1.0;
                    s[2] += r.yards.clamp(-10.0, 40.0) - 45.0 * r.interception as u8 as f64;
                }
            }
        }
    }
    let read = |s: &[f64; 3]| (s[1] / s[0], s[2] / s[1]);
    let ((n1, w1), (n2, w2)) = (read(&sums[0]), read(&sums[1]));
    println!("alone {n1:.3} of the throws at {w1:.2} each, two on him {n2:.3} at {w2:.2} ({} throws)", sums[1][0]);
    assert!(n2 < n1, "thrown to on {n1:.3} alone, {n2:.3} with two on him");
    assert!(w2 < w1, "worth {w1:.2} alone, {w2:.2} with two on him");
}

/// A defense sends the second man most on third and long, and least in short
/// yardage and near its goal.
#[test]
fn a_second_man_comes_most_on_third_and_long() {
    use crate::game::calling::bracket_down;
    assert!(bracket_down(3, 9.0, 60.0) > 1.6 && bracket_down(4, 5.0, 60.0) > 1.5);
    assert!(bracket_down(1, 10.0, 60.0) < 0.8 && bracket_down(3, 2.0, 60.0) < 0.8);
    assert!(bracket_down(3, 8.0, 8.0) < 0.5);
}

/// A sheet and a promise from before the first look load as they were.
#[test]
fn older_sheets_have_no_name_on_them() {
    use crate::training::seat::{SheetKind, SheetPlay};
    let p = SheetPlay {
        personnel: Personnel::P11,
        backfield: Backfield::Shotgun,
        set: Set::Doubles,
        play: SheetKind::Pass(3),
        hash: 0,
        order: None,
        look: None,
    };
    let old = serde_json::to_value(p).unwrap();
    assert!(old.get("look").is_none(), "a plain line says nothing about it");
    let back: SheetPlay = serde_json::from_value(old).unwrap();
    assert_eq!(back.look, None);
}
