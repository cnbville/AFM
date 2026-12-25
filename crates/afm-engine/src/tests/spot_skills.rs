//! A boy keeps the skills his spot doesn't use (2026-12-25): where another
//! spot would rate him higher he gives up what that spot asks for, never his
//! hands or his poise.

use super::{mean, prospects};
use crate::athlete::{create, skills_after_load};
use crate::attributes::Attr;
use crate::positions::Position;
use crate::rng::Rng;

#[test]
fn a_boys_hands_dont_go_to_another_spot() {
    let (mut n, mut low) = (0, 0);
    for k in 0..8_000 {
        let (tops, _, natural, _) = create(&mut Rng::new(41_000 + k), 66.0);
        if matches!(natural, Position::S | Position::LB) {
            n += 1;
            low += (tops.get(Attr::Catching).min(tops.get(Attr::Composure)) < 20.0) as u32;
        }
    }
    // Four in five safeties and half the linebackers were under it.
    assert!(n > 400, "{n} men");
    assert!(low * 20 < n, "{low} of {n} without hands or poise");
}

/// A file from when a whole skill went: each man gets his own back, the same
/// however often he is loaded, and the rest of him stays.
#[test]
fn an_old_files_safety_gets_his_hands_back() {
    let lost = [Attr::Catching, Attr::Composure];
    let men: Vec<_> =
        prospects(1_200, "spot-skills-old", 1.5).into_iter().filter(|p| p.position == Position::S).collect();
    assert!(men.len() > 20, "{} safeties", men.len());
    let mut hands = Vec::new();
    for man in &men {
        let mut old = man.clone();
        for a in lost {
            old.ceilings.set(a, 3.0);
            old.attributes.set(a, 2.0);
        }
        let mut twin = old.clone();
        skills_after_load(&mut old);
        skills_after_load(&mut twin);
        assert_eq!(old.attributes, twin.attributes);
        assert_eq!(old.ceilings, twin.ceilings);
        for a in Attr::ALL.into_iter().filter(|&a| !lost.contains(&a) && man.ceilings.get(a) > 40.0) {
            assert_eq!(old.attributes.get(a), man.attributes.get(a), "{}", a.label());
        }
        assert!(old.attributes.get(Attr::Catching) <= old.ceilings.get(Attr::Catching));
        hands.push(old.ceilings.get(Attr::Catching));
    }
    let typical = mean(&men.iter().map(|p| p.ceilings.get(Attr::Catching)).collect::<Vec<_>>());
    assert!((mean(&hands) - typical).abs() < 10.0, "ceilings {:.0}, a new boy's {typical:.0}", mean(&hands));
}
