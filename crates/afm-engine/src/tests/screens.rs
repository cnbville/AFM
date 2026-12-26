//! Screens (2026-12-26, `docs/match-engine.md`, "Screens at their real
//! share"): each goes to the man it is drawn for, the run a bubble is tagged
//! on goes away from it, and older films read the longer library.

use crate::game::OffScheme;
use crate::game::Staff;
use crate::game::calling::{Film, Memory, OffCtx, Situation, call_offense};
use crate::game::flow::quick_game;
use crate::game::playbook::*;
use crate::game::stats::PlayType;
use crate::game::synthetic::synthetic_league;
use crate::player::Level;
use crate::rng::Rng;

fn screens() -> Vec<usize> {
    (0..PASS_CONCEPTS.len()).filter(|&k| pass_concept(k).name.ends_with("screen")).collect()
}

fn sit(down: u8, togo: f64) -> Situation {
    super::personnel_fit::sit(down, togo, 60.0)
}

/// Every call of a staff over a spread of downs.
fn calls(staff: &Staff, ctx: &OffCtx, n: usize) -> Vec<OffCall> {
    let mem = Memory::default();
    let mut rng = Rng::new(1226);
    let downs = [(1, 10.0), (2, 8.0), (2, 4.0), (3, 7.0), (3, 14.0)];
    (0..n).map(|i| call_offense(staff, &mem, &sit(downs[i % 5].0, downs[i % 5].1), ctx, &mut rng)).collect()
}

/// A screen is called only with the man it goes to on the field. Without a
/// slot the bubble went to the split end's hitch instead.
#[test]
fn a_screen_has_its_man_on_the_field() {
    let mut seen = [0; 4];
    for scheme in [OffScheme::AirRaid, OffScheme::WideZone, OffScheme::PowerGap, OffScheme::SpreadOption] {
        for c in calls(&Staff::average(scheme), &super::personnel_fit::ctx(), 6_000) {
            let PlayKind::Pass(i) = c.kind else { continue };
            let Some(k) = screens().iter().position(|&s| s == i) else { continue };
            seen[k] += 1;
            let man = pass_concept(i).reads[0];
            assert!(c.formation.personnel.has(man), "{} from {}", pass_concept(i).name, c.formation.personnel.name());
        }
    }
    assert!(seen.iter().all(|&n| n > 0), "screens called: {seen:?}");
}

/// The run goes one way and the bubble tagged on it the other.
#[test]
fn a_run_goes_away_from_the_bubble_tagged_on_it() {
    let mut n = 0;
    for c in calls(&Staff::average(OffScheme::SpreadOption), &super::personnel_fit::ctx(), 20_000) {
        let PlayKind::Rpo(_, i) = c.kind else { continue };
        if pass_concept(i).depth != PassDepth::Screen {
            continue;
        }
        n += 1;
        let man = align(&c.formation, pass_concept(i).reads[0], 0.0, 0.0);
        assert!(man.y * c.dir < 0.0, "{} runs at the bubble", c.formation.personnel.name());
    }
    assert!(n > 50, "{n} bubbles tagged on runs");
}

/// A film saved before the tight end's screen joined the library reads as it
/// was, with nothing yet at the new place.
#[test]
fn an_older_film_reads_the_longer_library() {
    let mut film = Film::default();
    film.offense(
        &OffCall::new(Formation::plain(Personnel::P11, Backfield::Shotgun, 1.0), PlayKind::Pass(3), 1.0, false),
        1,
    );
    let mut v = serde_json::to_value(&film).unwrap();
    let old = PASS_CONCEPTS.len() - 1;
    for key in ["concepts", "faked"] {
        v[key].as_array_mut().unwrap().truncate(old);
    }
    let back: Film = serde_json::from_value(v).unwrap();
    assert_eq!(serde_json::to_value(&back).unwrap(), serde_json::to_value(&film).unwrap());
}

/// The tight end's screen is caught behind the line.
#[test]
fn a_tight_ends_screen_is_thrown_behind_the_line() {
    let teams = synthetic_league(Level::NFL, 8, 26);
    let (mut thrown, mut behind) = (0, 0);
    for g in 0..160u64 {
        let (a, b) = (g as usize % 8, (g as usize * 3 + 1) % 8);
        if a == b {
            continue;
        }
        let r = quick_game(&teams[a], &teams[b], Level::NFL, 26_000 + g);
        for p in &r.stats.plays {
            if p.kind == PlayType::Pass && p.call.contains("TE screen") && p.target.is_some() {
                thrown += 1;
                behind += (p.air_yards <= 0.5) as u32;
            }
        }
    }
    assert!(thrown > 40, "{thrown} tight ends' screens");
    assert!(behind as f64 > 0.9 * thrown as f64, "{behind} of {thrown} caught behind the line");
}
