//! Big leagues invite the right schools (2026-12-23): a school brings its
//! share of its state's homes, not the whole state; a league with no team
//! playing holds no deal and draws nobody; the league's members read the
//! school, and a power school never steps down.

use crate::same::Same;
use crate::world::World;
use crate::world::WorldOptions;
use crate::world::data::Division;
use crate::world::finance::{college, realign};

fn world() -> World {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2030, ..Default::default() });
    crate::world::finance::ensure(&mut w);
    w
}

fn find(w: &World, name: &str) -> usize {
    w.programs.iter().position(|p| p.real_name == name).unwrap_or_else(|| panic!("{name}"))
}

fn pull(w: &World, p: usize) -> f64 {
    let x = &w.programs[p];
    0.55 * x.fans.same_powf(1.5) + 0.25 * x.prestige + 0.2 * x.tradition
}

#[test]
fn a_school_brings_its_share_of_its_state() {
    let w = world();
    let (rice, texas) = (find(&w, "Rice"), find(&w, "Texas"));
    let market = |p: usize| college::media_value(&w, p) / pull(&w, p);
    assert!(market(rice) < market(texas), "Rice {} Texas {}", market(rice), market(texas));
    // One power school in a small state brings all of it: Nebraska's
    // market tops Rice's in a state fifteen times Nebraska's size.
    let neb = find(&w, "Nebraska");
    assert!(market(neb) > market(rice), "Nebraska {} Rice {}", market(neb), market(rice));
}

#[test]
fn no_deal_for_a_league_with_no_team_playing() {
    let w = world();
    for d in &w.finance.deals {
        let playing =
            w.programs.iter().any(|p| p.conference == d.conference && p.division == Division::FBS && p.plays(w.year));
        assert!(playing, "{} holds a deal with no team playing", d.conference);
    }
}

#[test]
fn the_members_read_the_school() {
    let w = world();
    // A power school is never asked to step down, and the reads are whole.
    for c in ["SEC", "Big Ten", "Mountain West"] {
        for p in
            (0..w.programs.len()).filter(|&p| w.programs[p].division == Division::FBS && w.programs[p].conference != c)
        {
            if let Some(x) = realign::case(&w, p, c, w.year) {
                assert!(x.read.is_finite() && x.draw > 0.0 && x.miles >= 0.0, "{c} {}", w.programs[p].real_name);
            }
        }
    }
    // Far from every member costs: San Diego State reads worse to the SEC
    // than to the Mountain West's map, all else its own.
    let sdsu = find(&w, "San Diego State");
    let sec = realign::case(&w, sdsu, "SEC", w.year).unwrap();
    assert!(sec.miles > realign::MAP_FREE + realign::MAP_SPAN * 0.5, "SEC miles {}", sec.miles);
    assert!(!sec.invited(), "the SEC would take San Diego State: {sec:?}");
}
