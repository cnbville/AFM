//! The usual man (`training/jobs.rs`, `data/job_mix.csv`): in an open career
//! a man learns from his own plays, read against what the usual man at his
//! level and spot does. The file has to fit the engine's plays: once an
//! engine change gives tight ends a third fewer passes, every tight end
//! would learn a third less of catching, for years. This plays a test
//! league's year at the FBS and the NFL and says so.
//! The fix is a new file, in the same pull request as the engine change:
//! `cargo run --release --bin job_mix -- fit 6` (about 35 minutes on 4
//! cores), which writes `crates/afm-engine/data/job_mix.csv`.

use afm_engine::attributes::Attr;
use afm_engine::player::Level;
use afm_engine::positions::Position;
use afm_tools::usual_man::lessons;

/// Work so rare that two leagues on the same engine are 18% apart in it.
const RARE: &[(Position, Attr)] =
    &[(Position::S, Attr::Blitzing), (Position::CB, Attr::Blitzing), (Position::EDGE, Attr::ZoneCoverage)];

#[test]
fn the_usual_man_does_what_the_file_says() {
    for level in [Level::FBS, Level::NFL] {
        let all = lessons(level, 1);
        assert!(all.len() > 100, "{} skills at the {}", all.len(), level.name());
        let moved: Vec<String> = all
            .iter()
            .filter(|(pos, a, mean)| !RARE.contains(&(*pos, *a)) && !(0.8..=1.2).contains(mean))
            .map(|(pos, a, mean)| format!("{} {} {mean:.2}", pos.name(), a.key()))
            .collect();
        assert!(
            moved.is_empty(),
            "the {} men of today's engine learn another amount than the usual one of what they do ({}): \
             run `cargo run --release --bin job_mix -- fit 6` and put the new crates/afm-engine/data/job_mix.csv in \
             this pull request",
            level.name(),
            moved.join(", ")
        );
    }
}
