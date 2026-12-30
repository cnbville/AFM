//! Lane J20: what you change on the call sheet holds in any weather. Your
//! additions, cuts and order carry into the dry and the wet version unless
//! you keep them to one, your coordinators' wet version opens with the
//! script, and a call of yours on the card is one the week practised.

use crate::game::calling::{Film, Situation};
use crate::game::playbook::{Backfield, Formation, OffCall, Personnel, PlayKind, RunConcept, Set};
use crate::game::sheet::{self, Card, Ctx};
use crate::game::synthetic::synthetic_league;
use crate::player::Level;
use crate::rng::Rng;
use crate::training::seat::{SheetKind, SheetPlay};
use crate::world::plans::{
    BOX_MAX, CUT, DraftIn, Entry, Play, WET, YOURS, add_line, draft_sides, dsheet_calls, edit_line, kickoff_card,
    sheet_calls, twin, wet_script,
};

fn sit(down: u8, togo: f64, yl: f64) -> Situation {
    Situation {
        down,
        togo,
        yardline_100: yl,
        score_diff: 0,
        quarter: 1,
        half_left: 900.0,
        game_left: 3600.0,
        timeouts: 3,
        opp_timeouts: 3,
        ease: 0.0,
        concede: false,
        def_ease: 0.0,
        def_concede: false,
        typical_ease: 0.0,
        typical_concede: false,
        college: true,
        school: false,
        lean: 0.0,
        weather: 0.0,
        half_go: false,
        fourth: Default::default(),
        trying: false,
        kick_reach: 0.0,
        for_kick: false,
    }
}

fn input() -> DraftIn {
    DraftIn {
        film: Film::default(),
        level: Level::FBS,
        two_from: 3.0,
        qb_run: 0.0,
        qb_legs: 0.0,
        seed: 20_261_206,
        favs: Vec::new(),
        tells: Vec::new(),
        designs: Vec::new(),
        players: 11,
        kill: 0.0,
        plan: Default::default(),
    }
}

/// Your coordinators' draft as your week has it: the AI's draft with the
/// script on the wet version.
fn yours() -> (Vec<Entry>, Vec<Entry>) {
    let teams = synthetic_league(Level::FBS, 2, 31);
    let (mut off, mut def) = draft_sides(&teams[0], &input(), [&[], &[]]);
    wet_script(&mut off);
    wet_script(&mut def);
    (off, def)
}

fn script(list: &[Entry], wet: bool) -> Vec<Play> {
    list.iter().filter(|e| e.k == sheet::SCRIPT && (e.marks & WET != 0) == wet).map(|e| e.play).collect()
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

#[test]
fn the_wet_version_opens_with_the_script() {
    let (off, def) = yours();
    for (side, list) in [("offense", &off), ("defense", &def)] {
        let dry = script(list, false);
        assert!(!dry.is_empty(), "{side}: the dry version has a script");
        assert_eq!(script(list, true), dry, "{side}: the wet script is the dry one, in its order");
        // A cut mark on the wet script is his reason in the weather.
        for e in list.iter().filter(|e| e.k == sheet::SCRIPT && e.marks & WET != 0 && e.marks & CUT != 0) {
            assert!(!e.why.is_empty(), "{side}: a cut mark says why");
        }
        let cut = list.iter().filter(|e| e.k == sheet::SCRIPT && e.marks & WET != 0 && e.marks & CUT != 0).count();
        println!("{side}: {} script plays, {cut} marked for a cut in the weather", dry.len());
    }
    // AI staffs' kickoff cards keep their draft: no wet script.
    let teams = synthetic_league(Level::FBS, 2, 31);
    let card = kickoff_card(&teams[0], &input());
    assert!(card.wet.iter().all(|b| sheet::split(b.0).0 != sheet::SCRIPT), "an AI staff's wet version has no script");
    assert!(card.dwet.iter().all(|b| sheet::split(b.0).0 != sheet::SCRIPT));
}

#[test]
fn a_game_in_the_rain_opens_with_your_script() {
    let (mut off, _) = yours();
    // Your order: the script's last play first, on both versions.
    let dry_script =
        |off: &[Entry], i: usize| (0..i).rev().find(|&j| off[j].k == sheet::SCRIPT && off[j].marks & WET == 0);
    let mut i = off.iter().rposition(|e| e.k == sheet::SCRIPT && e.marks & WET == 0).unwrap();
    let moved = off[i].play;
    while let Some(j) = dry_script(&off, i) {
        edit_line(&mut off, i, "up", true).unwrap();
        i = j;
    }
    let first = script(&off, false)[0];
    assert_eq!(first, moved, "your play leads the script");
    assert_eq!(script(&off, true), script(&off, false), "your order holds on the wet version");
    let card = Card {
        sheet: sheet_calls(&off, false, |_| None),
        wet: sheet_calls(&off, true, |_| None),
        stick: 1.0,
        ..Default::default()
    };
    let own = OffCall::new(Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0), PlayKind::Pass(0), 1.0, false);
    let ctx = Ctx { wet: true, ..Default::default() };
    let mut rng = Rng::new(7);
    let (call, scripted) = sheet::off_call(&card, &sit(1, 10.0, 75.0), &own, |_, _| 0.0, ctx, &mut rng, |_| own)
        .expect("a call off the card");
    assert!(scripted, "the rain's first snap is the script's");
    assert_eq!(call.why, "the opening script");
    let Play::Off(p) = first else { unreachable!() };
    let kind = match p.play {
        SheetKind::Run(r) => PlayKind::Run(r),
        SheetKind::Pass(i) => PlayKind::Pass(i as usize),
        SheetKind::Design(_) => unreachable!(),
    };
    assert_eq!(call.kind.is_run(), kind.is_run(), "your first scripted play: {:?} against {:?}", call.kind, kind);
}

/// Room for your play in a box your coordinators filled to the card's limit
/// (a caller who mixes his calls does): their last play there comes off
/// both versions, as you would cut it.
fn make_room(off: &mut Vec<Entry>, k: u8) {
    let count = |off: &[Entry], wet: u8| off.iter().filter(|e| e.k == k && e.marks & WET == wet).count();
    while let Some(wet) = [0, WET].into_iter().find(|&wet| count(off, wet) >= BOX_MAX) {
        println!("box {k}: {} dry plays, {} wet", count(off, 0), count(off, WET));
        let last = off.iter().rposition(|e| e.k == k && e.marks & WET == wet).unwrap();
        edit_line(off, last, "cut", true).unwrap();
    }
}

#[test]
fn an_addition_and_a_cut_hold_on_both_versions() {
    let (mut off, _) = yours();
    let k = sheet::key(sheet::FIRST, 1);
    make_room(&mut off, k);
    // Added on the dry version: on the wet one too, with your mark.
    add_line(&mut off, k, 0, qb_power(), true).unwrap();
    let mine: Vec<&Entry> = off.iter().filter(|e| e.k == k && e.play == qb_power()).collect();
    assert_eq!(mine.len(), 2, "on both versions");
    assert!(mine.iter().all(|e| e.marks & YOURS != 0));
    assert!(mine.iter().any(|e| e.marks & WET != 0) && mine.iter().any(|e| e.marks & WET == 0));
    // Kept to one version: on that one only.
    let k2 = sheet::key(sheet::THIRD_SHORT, 2);
    make_room(&mut off, k2);
    add_line(&mut off, k2, WET, qb_power(), false).unwrap();
    assert_eq!(off.iter().filter(|e| e.k == k2 && e.play == qb_power()).count(), 1);
    // A cut on the dry version is a cut on the wet one.
    let i = (0..off.len())
        .find(|&i| off[i].marks & WET == 0 && off[i].marks & YOURS == 0 && twin(&off, i).is_some())
        .unwrap();
    let (kk, play) = (off[i].k, off[i].play);
    let lines =
        |off: &[Entry], wet: u8| off.iter().filter(|e| e.k == kk && e.play == play && e.marks & WET == wet).count();
    let before = [lines(&off, 0), lines(&off, WET)];
    edit_line(&mut off, i, "cut", true).unwrap();
    assert_eq!([lines(&off, 0), lines(&off, WET)], [before[0] - 1, before[1] - 1], "cut from both");
    // A cut kept to the wet version leaves the dry one.
    let i = (0..off.len())
        .find(|&i| off[i].marks & WET != 0 && off[i].marks & YOURS == 0 && twin(&off, i).is_some())
        .unwrap();
    let (kk, play) = (off[i].k, off[i].play);
    let lines =
        |off: &[Entry], wet: u8| off.iter().filter(|e| e.k == kk && e.play == play && e.marks & WET == wet).count();
    let before = [lines(&off, 0), lines(&off, WET)];
    edit_line(&mut off, i, "cut", false).unwrap();
    assert_eq!([lines(&off, 0), lines(&off, WET)], [before[0], before[1] - 1], "the dry line stays");
    // Put back on the wet version, then taken off it again.
    let i = off.iter().rposition(|e| e.k == kk && e.play == play && e.marks & WET == 0).unwrap();
    assert!(twin(&off, i).is_none());
    edit_line(&mut off, i, "other_on", true).unwrap();
    assert!(twin(&off, i).is_some());
    edit_line(&mut off, i, "other_off", true).unwrap();
    assert!(twin(&off, i).is_none());
}

#[test]
fn your_play_on_the_card_was_practised_in_any_weather() {
    let (mut off, mut def) = yours();
    let k = sheet::key(sheet::FIRST, 1);
    make_room(&mut off, k);
    add_line(&mut off, k, 0, qb_power(), true).unwrap();
    let card = Card {
        sheet: sheet_calls(&off, false, |_| None),
        wet: sheet_calls(&off, true, |_| None),
        dsheet: dsheet_calls(&def, false),
        dwet: dsheet_calls(&def, true),
        ..Default::default()
    };
    let qp = PlayKind::Run(RunConcept::QbPower);
    assert!(card.practised(qp, Personnel::P11), "your added play is on the card");
    assert!(
        card.wet.iter().flat_map(|b| b.1.iter()).any(|x| x.3 == qp),
        "and on the wet version the engine reads in the rain"
    );
    assert!(!card.practised(qp, Personnel::P22), "not in a personnel the card doesn't have");
    // The defense the same way.
    let dplay = def.iter().find(|e| e.marks & WET == 0).unwrap().play;
    let Play::Def(c, p) = dplay else { unreachable!() };
    assert!(card.dpractised(c, p));
    def.retain(|e| e.play != dplay);
    let card = Card { dsheet: dsheet_calls(&def, false), dwet: dsheet_calls(&def, true), ..Default::default() };
    assert!(!card.dpractised(c, p));
}
