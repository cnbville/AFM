//! Practice hurts every body part a game does, by each level's real shares
//! (`data/real-world/practice_injuries.json`).

use crate::game::sim::{InjuryKind as K, Weak, practice_mix as level_mix};
use crate::player::Level;
use crate::rng::Rng;
use crate::training::rules::Tier;
use crate::training::seat::{practice_guarded, practice_kind, practice_mix, practice_weak};

fn share(mix: &[(K, f64)], kinds: &[K]) -> f64 {
    let total: f64 = mix.iter().map(|e| e.1).sum();
    mix.iter().filter(|e| kinds.contains(&e.0)).map(|e| e.1).sum::<f64>() / total
}

/// Every kind is in every level's mix once, and the parts with a real
/// practice share sit on it.
#[test]
fn practice_shares_are_real() {
    for level in [Level::HS, Level::FBS, Level::FCS, Level::SmallCollege, Level::NFL] {
        let mix = level_mix(level);
        for &(k, _) in &crate::game::sim::GAME_INJURIES {
            assert_eq!(mix.iter().filter(|e| e.0 == k && e.1 > 0.0).count(), 1, "{level:?} {k:?}");
        }
        let total: f64 = mix.iter().map(|e| e.1).sum();
        assert!((total - 100.0).abs() < 1e-9, "{level:?}: {total}");
    }
    let near = |level: Level, kinds: &[K], real: f64, off: f64| {
        let s = share(level_mix(level), kinds);
        assert!((s - real).abs() < off, "{level:?} {kinds:?}: {s:.3} against {real}");
    };
    near(Level::FBS, &[K::Knee, K::Acl], 0.153, 0.003);
    near(Level::FBS, &[K::Shoulder], 0.121, 0.003);
    near(Level::FBS, &[K::AnkleSprain, K::HighAnkleSprain], 0.118, 0.003);
    near(Level::FBS, &[K::Calf, K::Achilles], 0.036, 0.003);
    near(Level::HS, &[K::Knee, K::Acl], 0.133, 0.003);
    near(Level::HS, &[K::AnkleSprain, K::HighAnkleSprain], 0.122, 0.003);
    // The hip, thigh and upper leg count bruises too, so the strains there
    // stay a little under.
    let thigh = share(level_mix(Level::FBS), &[K::Hamstring, K::Quad, K::Groin, K::Hip]);
    assert!((0.15..0.199).contains(&thigh), "{thigh:.3}");
    let head = share(level_mix(Level::HS), &[K::Concussion]);
    assert!((0.12..0.17).contains(&head), "{head:.3}");
    // A pro's strains by muscle.
    let strains = [K::Hamstring, K::Groin, K::Calf, K::Quad];
    let all = share(level_mix(Level::NFL), &strains);
    for (k, real) in strains.iter().zip([0.55, 0.24, 0.13, 0.08]) {
        let s = share(level_mix(Level::NFL), &[*k]) / all;
        assert!((s - real).abs() < 0.05, "{k:?}: {s:.3} against {real}");
    }
}

/// The guard, contact and a weak part move only their own kinds, and the
/// parts practice never hurt before are drawn.
#[test]
fn practice_pulls_move_their_own_kinds() {
    for tier in [Tier::High, Tier::College, Tier::Pro] {
        let plain = practice_mix(tier, 1.0, 1.0, 1.0);
        let total = |m: &[(K, f64)]| m.iter().map(|e| e.1).sum::<f64>();
        let guarded = practice_mix(tier, 1.0, 1.0, 0.85);
        let f = practice_guarded(tier, 1.0, 1.0, 0.85);
        for (a, b) in plain.iter().zip(&guarded) {
            let want = a.1 / total(&plain) * if a.0.soft_tissue() { 0.85 } else { 1.0 };
            assert!((f * b.1 / total(&guarded) - want).abs() < 1e-12, "{tier:?} {:?}", a.0);
        }
        let pulled = practice_mix(tier, 1.5, 1.3, 1.0);
        for (a, b) in plain.iter().zip(&pulled) {
            let want = match a.0 {
                K::Concussion | K::Shoulder | K::Neck => 1.5,
                K::Hamstring | K::Groin | K::Calf | K::Quad | K::Achilles => 1.3,
                _ => 1.0,
            };
            assert!((b.1 / a.1 - want).abs() < 1e-12, "{tier:?} {:?}", a.0);
        }
        // A man back from a groin strain hurts it again more easily in
        // practice too.
        let weak = Some(Weak { kind: K::Groin, rr: 5.0, left: 0.0 });
        assert!(practice_weak(tier, 1.0, 1.0, 1.0, weak) > 1.0);
        let mut rng = Rng::new(7);
        let mut seen = std::collections::BTreeMap::new();
        for _ in 0..20_000 {
            *seen.entry(format!("{:?}", practice_kind(&mut rng, tier, 1.0, 1.0, 1.0, None))).or_insert(0) += 1;
        }
        assert_eq!(seen.len(), 19, "{tier:?}: {seen:?}");
    }
}
