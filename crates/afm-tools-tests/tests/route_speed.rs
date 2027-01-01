//! How fast receivers get down the field (`docs/match-engine.md`, "How fast
//! receivers get down the field"). NFL tracking has a go route 6.1 yards past
//! the line two seconds after the snap and 13.4 after three; the game had it
//! at 11.2 and 20.5. `route_check` prints the whole read.

use afm_engine::player::Level;
use afm_tools::pace::{GAINS, STEPS, WIDE, read};

#[test]
fn receivers_get_deep_as_real_ones_do() {
    let at = |tenths: usize| STEPS.iter().position(|&s| s == tenths).expect("a step");
    for (level, two, three) in
        [(Level::NFL, 5.3..7.5, 12.0..15.5), (Level::FBS, 4.8..7.3, 11.0..15.0), (Level::HS, 3.5..6.5, 9.0..14.0)]
    {
        let r = read(level, 12, 11);
        let go = &r.men["go"];
        assert!(go.men > 60, "{} go routes at the {}", go.men, level.name());
        let (a, b) = (go.depth[at(20)], go.depth[at(30)]);
        assert!(two.contains(&a) && three.contains(&b), "{} go route {a:.1} and {b:.1} yards deep", level.name());
        // He leaves from a stance and never reaches his forty's speed.
        assert!(go.speed[at(5)] < 2.5 && go.fast[at(30)] < 9.8, "{:?} {:?}", go.speed, go.fast);
        // A break costs him ground on a man who runs straight on.
        assert!(r.men["hitch"].depth[at(30)] < b, "{:?}", r.men["hitch"].depth);
    }
}

/// Nobody runs a forty with the ball in the open field (`docs/match-engine.md`,
/// "Nobody runs a forty with the ball"): NFL runs of 40 yards and more topped
/// out at 10.3 yards a second (real 9.8), and a receiver with room picked up
/// three times the speed a real one does.
#[test]
fn men_run_in_the_open_field_as_real_ones_do() {
    // 60 games have 125 moments with nobody near him, and swing by 0.25.
    let r = read(Level::NFL, 400, 11);
    let top = |name: &str| r.tops.iter().find(|t| t.0 == name).unwrap_or_else(|| panic!("no {name}")).1;
    let long = top("runner, 20 to 39 yards");
    assert!(long.2 > 20 && (8.4..9.6).contains(&long.0) && long.1 < 10.4, "runs of 20 to 39 yards: {long:?}");
    let gain = |name: &str| &r.gains[GAINS.iter().position(|g| *g == name).expect("a gain")];
    // From 5 to 6 yards a second: real +0.42 with nobody near him, and he
    // loses speed with a man on him.
    let free = gain("after a catch, the carrier, nearest defender 8 to 60 yards off")[1];
    let close = gain("after a catch, the carrier, nearest defender 0 to 2 yards off")[1];
    assert!(free.0 > 40 && free.1 < 1.4, "with room {free:?}");
    assert!(close.0 > 40 && close.1 < free.1 - 0.4, "with a man on him {close:?}, with room {free:?}");
}

/// Jet sweeps and tosses at a real one's pace (`wide_runs.json`): the jet man
/// had the ball a quarter of a second after the snap at a full sprint and was
/// over the line at 1.7 seconds (real 3.1), the toss at 1.9 (real 3.5).
#[test]
fn jets_and_tosses_take_as_long_as_real_ones() {
    let r = read(Level::NFL, 120, 11);
    let wide = |name: &str| r.wide.iter().find(|t| t.0 == name).unwrap_or_else(|| panic!("no {name}")).1;
    for (name, lo, hi) in [(WIDE[0], 2.4, 3.6), (WIDE[1], 6.8, 8.6), (WIDE[2], 2.7, 4.0), (WIDE[3], 5.0, 7.0)] {
        let v = wide(name);
        assert!(v.2 > 30 && (lo..hi).contains(&v.0), "{name}: {v:?}");
    }
}
