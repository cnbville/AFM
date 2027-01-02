//! A man who just signed lives with his pay (Cain 2027-01-02): no complaint,
//! no agent at your door and no camp mood over his money until the first
//! season of the new money is over, then only a market far past him.

use crate::positions::Position;
use crate::tests::legacy::seat;
use crate::world::World;
use crate::world::folk::claims;
use crate::world::people::{self, PAY_FAR, Why};
use crate::world::pro::money::{self, Kind};

/// Your first receiver, on a deal of this kind whose money starts `starts`
/// years from now and pays `share` of what the market would.
fn man(w: &mut World, kind: Kind, starts: i32, share: f64) -> usize {
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    let year = w.year;
    let i = w.clubs[t].depth[Position::WR.index()][0];
    let c = w.people[i].pro.as_mut().unwrap();
    c.accrued = 6;
    c.credited = 6;
    // A star, so his market is well over the minimum.
    for a in crate::attributes::Attr::ALL {
        w.people[i].player.attributes.set(a, 17.0);
    }
    w.people[i].player.age = 27;
    deal(w, i, kind, starts, 1.0);
    let worth = people::pay_and_worth(w, i).unwrap().1;
    deal(w, i, kind, year + starts - w.year, worth * share);
    i
}

fn deal(w: &mut World, i: usize, kind: Kind, starts: i32, apy: f64) {
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    let k = money::build(t, kind, w.year + starts, &money::Terms::flat(4, apy));
    w.people[i].pro.as_mut().unwrap().contract = Some(k);
}

fn minds(w: &World, i: usize) -> bool {
    people::pay_he_minds(w, i).is_some_and(|(apy, worth)| worth > apy)
}

fn gripes(w: &World, i: usize) -> bool {
    claims::player(w, i).has(claims::Kind::Pay)
}

#[test]
fn a_signed_extension_counts_before_its_money_starts() {
    let mut w = seat("nfl");
    // Half his market, on an extension whose new money starts next year.
    let i = man(&mut w, Kind::Extension, 1, 0.5);
    assert!(!minds(&w, i) && !gripes(&w, i));
    // The season of the new money too.
    w.year += 1;
    assert!(!minds(&w, i) && !gripes(&w, i));
    // After it, a market that has run far past him is his to mind.
    w.year += 1;
    assert!(minds(&w, i) && gripes(&w, i));
}

#[test]
fn later_only_a_market_far_past_him_bothers_him() {
    let mut w = seat("nfl");
    let near = 1.0 / (PAY_FAR - 0.1);
    let i = man(&mut w, Kind::Veteran, -1, near);
    assert!(!minds(&w, i) && !gripes(&w, i), "a season in, a little under is nothing");
    let far = 1.0 / (PAY_FAR + 0.1);
    let i = man(&mut w, Kind::Veteran, -1, far);
    assert!(minds(&w, i));
    // In his deal's last year he wants the next one: any gap does.
    let i = man(&mut w, Kind::Veteran, -3, near);
    assert!(minds(&w, i));
    // A tag is not a deal he chose.
    let i = man(&mut w, Kind::Franchise, 0, near);
    assert!(minds(&w, i));
}

#[test]
fn signing_ends_the_sour_money_and_an_older_save_is_mended() {
    let mut w = seat("nfl");
    let i = man(&mut w, Kind::Extension, 1, 0.5);
    let sour = |w: &mut World| {
        w.people[i].mood = -0.4;
        w.people[i].mood_why = Why::Money as u8;
    };
    // A save from before: camp's reason stayed on a man who signed since.
    sour(&mut w);
    people::pay_after_load(&mut w);
    assert_eq!(Why::from_u8(w.people[i].mood_why), Why::Settled);
    assert!(w.people[i].mood >= 0.0);
    // A man who does mind keeps it.
    deal(&mut w, i, Kind::Veteran, -3, 1.0e6);
    sour(&mut w);
    people::pay_after_load(&mut w);
    assert_eq!(Why::from_u8(w.people[i].mood_why), Why::Money);
    // Signing a new one ends it.
    people::pay_settled(&mut w.people[i]);
    assert_eq!(Why::from_u8(w.people[i].mood_why), Why::Settled);
}
