//! How fast receivers get down the field (`docs/match-engine.md`, "How fast
//! receivers get down the field"). NFL tracking has a go route 6.1 yards past
//! the line two seconds after the snap and 13.4 after three; the game had it
//! at 11.2 and 20.5. `route_check` prints the whole read.

use afm_engine::player::Level;
use afm_tools::pace::{STEPS, read};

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
