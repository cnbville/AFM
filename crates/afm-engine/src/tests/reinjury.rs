//! Engine gaps item 17 (`GAPS.md`, "Playing on or coming back costs
//! nothing past the game"): a hurt or healing body part goes again more
//! easily than a sound one and for longer, in the game he plays on it and
//! in the weeks after he is back, at every level and in practice too.

use crate::calendar::Date;
use crate::game::sim::{
    AGAIN_LONGER, InjuryKind as K, STRAIN_CLEARED, Weak, again_weeks, concussion_dose, hampered, weak_mix, weakness,
};
use crate::game::synthetic::synthetic_league;
use crate::game::{GameResult, quick_game};
use crate::player::Level;
use crate::training::seat::{HEALING_KEEP, SeatTraining};

#[test]
fn a_healing_part_is_weaker_the_fresher_it_is() {
    let (fresh, cleared) = weakness(K::Hamstring);
    assert!(fresh > cleared && cleared > 1.0);
    // Hurt on day 0, due back on day 21.
    let at = |d: i32| Weak::healing(K::Hamstring, 0, 21, d);
    let day0 = at(0).unwrap();
    assert!((day0.rr as f64 - fresh).abs() < 1e-4 && (day0.left - 3.0).abs() < 1e-4);
    let mid = at(14).unwrap();
    assert!(mid.rr < day0.rr && mid.rr as f64 > cleared && (mid.left - 1.0).abs() < 1e-4);
    let back = at(21).unwrap();
    assert!((back.rr as f64 - cleared).abs() < 1e-4 && back.left == 0.0);
    // Back three weeks: the excess has fallen by e.
    let later = at(42).unwrap();
    assert!((later.rr as f64 - (1.0 + (cleared - 1.0) / std::f64::consts::E)).abs() < 1e-3);
    assert!(at(21 + HEALING_KEEP).is_none(), "sound again once the store lets it go");
    // A bruise or a bone heals sound: weak only until he is due back.
    assert!(Weak::healing(K::Bruise, 0, 7, 3).is_some());
    assert!(Weak::healing(K::Fracture, 0, 42, 42).is_none());
    // A concussion is far weaker fresh than cleared.
    let (cf, cc) = weakness(K::Concussion);
    assert!(cf > 10.0 * cc);
}

#[test]
fn a_weak_mix_moves_only_its_own_kind() {
    let mix = [(K::Hamstring, 22.0), (K::AnkleSprain, 15.0), (K::Knee, 14.0), (K::Bruise, 10.0)];
    let total: f64 = mix.iter().map(|e| e.1).sum();
    // A sound man draws the same mix at the same chance.
    let (same, f) = weak_mix(&mix, None);
    assert_eq!(same, mix);
    assert_eq!(f, 1.0);
    let w = Weak { kind: K::Hamstring, rr: 3.0, left: 1.0 };
    let (out, f) = weak_mix(&mix, Some(w));
    let out_total: f64 = out.iter().map(|e| e.1).sum();
    for (a, b) in mix.iter().zip(out.iter()) {
        let before = a.1 / total;
        let after = f * b.1 / out_total;
        let want = if a.0 == K::Hamstring { 3.0 * before } else { before };
        assert!((after - want).abs() < 1e-12, "{:?}: {after} against {want}", a.0);
    }
    // A part the mix doesn't hold changes nothing.
    let (other, f) = weak_mix(&mix, Some(Weak { kind: K::Groin, rr: 3.0, left: 0.0 }));
    assert_eq!(other, mix);
    assert_eq!(f, 1.0);
}

#[test]
fn a_re_injury_keeps_what_was_left_and_runs_longer() {
    let w = Some(Weak { kind: K::Hamstring, rr: 4.0, left: 1.5 });
    assert_eq!(again_weeks(w, K::Hamstring, 2.0), (1.5 + 2.0 * AGAIN_LONGER, Some(1.5)));
    assert_eq!(again_weeks(w, K::AnkleSprain, 2.0), (2.0, None), "another part is a new injury");
    assert_eq!(again_weeks(None, K::Hamstring, 2.0), (2.0, None));
}

#[test]
fn a_concussion_played_on_heals_slower() {
    assert_eq!(concussion_dose(0), 1.0);
    let three = concussion_dose(3);
    let twenty = concussion_dose(20);
    // Charek et al. 2020: 1.5 times after 15 minutes or less, 2.3 after more.
    assert!((1.4..1.65).contains(&three), "{three}");
    assert!((2.1..2.45).contains(&twenty), "{twenty}");
    assert!((1..60).all(|s| concussion_dose(s) > concussion_dose(s - 1)));
}

#[test]
fn the_healing_store_keeps_the_last_injury_and_lets_it_go() {
    let mut t = SeatTraining::default();
    let d = Date(10_000);
    t.log_hurt(7, K::Hamstring, 21, d);
    let fresh = t.weak(7, d).unwrap();
    assert_eq!(fresh.kind, K::Hamstring);
    assert!((t.weak(7, d.add(21)).unwrap().rr as f64 - STRAIN_CLEARED).abs() < 1e-3);
    assert!(t.weak(8, d).is_none(), "nobody else is weak");
    assert!(!t.healing[&7].again);
    // A bruise he is back from sooner doesn't hide the hamstring.
    t.log_hurt(7, K::Bruise, 3, d.add(2));
    assert_eq!(t.weak(7, d.add(3)).unwrap().kind, K::Hamstring);
    // Back on day 21, the same hamstring goes on day 25: a re-injury.
    t.log_hurt(7, K::Hamstring, 30, d.add(25));
    assert!(t.healing[&7].again && t.healing[&7].from == d.add(25));
    // Long sound, he is let go at the next sweep.
    t.log_hurt(9, K::Knee, 5, d.add(55 + HEALING_KEEP + 10));
    assert!(!t.healing.contains_key(&7) && t.healing.contains_key(&9));
}

/// `n` NFL games of the test league, team 0 of each with every man weak
/// in `weak` (or sound), the same seeds either way.
fn games(n: u64, weak: Option<Weak>) -> Vec<GameResult> {
    let mut teams = synthetic_league(Level::NFL, 2 * n as usize, 41);
    (0..n as usize)
        .map(|g| {
            for p in teams[2 * g].players.iter_mut() {
                p.weak = weak;
            }
            quick_game(&teams[2 * g], &teams[2 * g + 1], Level::NFL, 7_400_011 + g as u64)
        })
        .collect()
}

#[test]
fn a_weak_part_goes_again_more_often_and_for_longer() {
    // 200 games: team 0's sound men pull about 15 hamstrings a 100 games
    // (14.9 on main, 15.3 with the pocket lane, 1,000 games each; 10 to 23
    // a 100), so at 100 the guard below sat inside the noise and any lane
    // that moved the games could tip it (the pocket lane's merge drew 7).
    let n = 200;
    let hams = |res: &[GameResult]| -> Vec<crate::game::sim::Injury> {
        let all = res.iter().flat_map(|r| r.injuries.iter());
        all.filter(|(t, i)| *t == 0 && i.kind == K::Hamstring).map(|(_, i)| i.clone()).collect()
    };
    let sound = games(n, None);
    let weak = games(n, Some(Weak { kind: K::Hamstring, rr: 6.0, left: 1.0 }));
    let (before, after) = (hams(&sound), hams(&weak));
    assert!(before.len() >= 8, "{} hamstrings for team 0 in {n} games", before.len());
    assert!(after.len() >= 3 * before.len(), "weak hamstrings {} against {} sound", after.len(), before.len());
    // A weak man's hamstring is the same one going again: it keeps the
    // week he had left and runs longer than a first one. (A man hurt
    // somewhere else first plays on that part instead: one weak part at a
    // time.)
    let again = after.iter().filter(|i| i.again == Some(1.0)).count();
    assert!(again * 10 >= after.len() * 9, "{again} of {} went again", after.len());
    for i in &after {
        assert!(i.again.is_none_or(|a| a == 1.0), "{i:?}");
        assert!(i.again.is_none() || i.weeks >= 1.0, "{i:?}");
    }
    // A man hurt again in the part he is playing on has one injury, made
    // worse, not two. (Only a man hurt in a third part in between, playing
    // on that one, can have two.)
    let (mut all, mut twice) = (0, 0);
    for r in sound.iter().chain(&weak) {
        let mut seen = std::collections::HashSet::new();
        for (t, i) in &r.injuries {
            all += 1;
            if !seen.insert((*t, i.id, i.kind)) {
                twice += 1;
            }
        }
    }
    assert!(twice * 100 <= all, "{twice} of {all} injuries a second one of the same part in a game");
}

#[test]
fn a_man_playing_on_hurt_plays_on_his_weakest_part() {
    let teams = synthetic_league(Level::NFL, 2, 41);
    let gp = &teams[0].players[0];
    assert_eq!(hampered(gp, Some(K::AnkleSprain)).weak, Some(Weak::fresh(K::AnkleSprain)));
    assert_eq!(hampered(gp, None).weak, gp.weak);
    // Sound at kickoff: the only weak parts are the ones hurt in the game.
    let res = games(120, None);
    let played = res.iter().flat_map(|r| r.injuries.iter()).filter(|(_, i)| i.played > 0).count();
    assert!(played >= 60, "{played} men played on a hurt part in 120 games");
    for (_, i) in res.iter().flat_map(|r| r.injuries.iter()) {
        if let Some(before) = i.again {
            assert!(i.weeks >= before, "made worse but no longer: {i:?}");
        }
    }
}
