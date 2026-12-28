//! The chain reaction (Ground GR21): a high school climbs on its old
//! players in college and the NFL and slowly falls back when they stop.

use crate::player::PlayingTime;
use crate::same::Same;
use crate::world::data::Division;
use crate::world::high_school::{
    self, CLIMB_CAP, CLIMB_MIN_SCHOOLS, CLIMB_SWING, Chain, FORM_DOWN, FORM_UP, HsSeason, NAME_STEP, alumni_value,
    climb, state_form, transfer_rule,
};
use crate::world::recruiting::move_in_chance;
use crate::world::{Stage, World, WorldOptions};

fn world() -> World {
    World::empty(WorldOptions { scale: 0.02, history_years: 0, start_year: 2030, ..Default::default() })
}

/// The state with the most schools, its schools from the lowest prestige
/// up, with nobody counted as an old player of any of them.
fn quiet_state(w: &mut World) -> Vec<usize> {
    let s = (0..w.states.len()).max_by_key(|&s| w.states[s].schools.len()).unwrap();
    let mut schools = w.states[s].schools.clone();
    schools.sort_by(|&a, &b| w.high_schools[a].prestige.same_cmp(&w.high_schools[b].prestige).then(a.cmp(&b)));
    for p in w.people.iter_mut() {
        if schools.contains(&p.hs) && p.stage != Stage::HighSchool {
            p.stage = Stage::Done;
        }
    }
    schools
}

/// Makes `n` new people old players of school `h`, starting at a power
/// program.
fn alumni(w: &mut World, h: usize, n: usize) {
    let power = (0..w.programs.len())
        .find(|&c| w.programs[c].division == Division::FBS && w.programs[c].power_conference(w.year))
        .unwrap();
    let mut p = w.people[0].clone();
    p.stage = Stage::College;
    p.college = Some(power);
    p.hs = h;
    p.last_role = Some(PlayingTime::Starter);
    p.pro = None;
    for _ in 0..n {
        w.people.push(p.clone());
    }
}

/// Old players in line with each school's name: about 20 at the top of
/// the state, none at the bottom.
fn in_line(w: &mut World, schools: &[usize]) {
    for &h in schools {
        let n = (w.high_schools[h].prestige * 20.0).round() as usize;
        alumni(w, h, n);
    }
}

fn mean(w: &World, schools: &[usize]) -> f64 {
    schools.iter().map(|&h| w.high_schools[h].prestige).sum::<f64>() / schools.len() as f64
}

#[test]
fn a_school_whose_players_make_it_climbs_and_a_quiet_one_falls_slowly() {
    let mut w = world();
    let schools = quiet_state(&mut w);
    assert!(schools.len() >= CLIMB_MIN_SCHOOLS, "a state with schools");
    let (low, top) = (schools[0], *schools.last().unwrap());
    let (low0, top0) = (w.high_schools[low].prestige, w.high_schools[top].prestige);
    let mean0 = mean(&w, &schools);
    in_line(&mut w, &schools);
    // The low school sends 30 to power programs; the top school's stop.
    alumni(&mut w, low, 30);
    let top_count = (top0 * 20.0).round() as usize;
    let mut gone = 0;
    for p in w.people.iter_mut().filter(|p| p.hs == top && p.stage == Stage::College) {
        p.stage = Stage::Done;
        gone += 1;
    }
    assert_eq!(gone, top_count);
    let rng = w.rng.clone();
    climb(&mut w);
    // The climb draws nothing from the world's stream.
    assert_eq!(rng.clone().next(), w.rng.clone().next());
    // A year's step: the riser's form a third of the way to its reading,
    // the quiet one's a sixth, so the climb is quicker than the fade.
    let (low1, top1) = (w.high_schools[low].prestige, w.high_schools[top].prestige);
    assert!(low1 > low0 && low1 - low0 <= CLIMB_SWING * FORM_UP * CLIMB_CAP + 1e-9, "{low0} -> {low1}");
    assert!(top1 < top0 && top0 - top1 <= CLIMB_SWING * FORM_DOWN * CLIMB_CAP + 1e-9, "{top0} -> {top1}");
    assert!(low1 - low0 > top0 - top1, "a climb takes hold faster than a name fades");
    let _ = mean0;
    let c = &w.high_schools[low].chain;
    assert_eq!(
        (c.college as usize, c.power as usize, c.nfl),
        ((low0 * 20.0).round() as usize + 30, (low0 * 20.0).round() as usize + 30, 0)
    );
    assert_eq!(c.years, vec![(w.year, low1 as f32)]);
    // Years on, the riser has climbed far and the quiet school fallen.
    let first = w.year;
    for _ in 1..15 {
        w.year += 1;
        climb(&mut w);
    }
    assert!(w.high_schools[low].prestige > low0 + 0.2, "{low0} -> {}", w.high_schools[low].prestige);
    assert!(w.high_schools[top].prestige < top0 - 0.05, "{top0} -> {}", w.high_schools[top].prestige);
    // Never more than the swing from its name.
    for &h in &schools {
        let x = &w.high_schools[h];
        assert!((x.prestige - x.chain.start).abs() <= CLIMB_SWING * CLIMB_CAP + 1e-9);
    }
    // Its why says where it stood and what its players do.
    let why = high_school::chain_why(&w.high_schools[low], first);
    assert!(why.starts_with("climbed from") && why.contains("old players in college"), "{why}");
    let fell = high_school::chain_why(&w.high_schools[top], first);
    assert!(fell.starts_with("fell back"), "{fell}");
}

#[test]
fn a_name_swings_with_its_players_but_never_far_and_the_state_holds() {
    let mut w = world();
    let schools = quiet_state(&mut w);
    let mean0 = mean(&w, &schools);
    // Every school's old players, in reverse of its name.
    for (k, &h) in schools.iter().enumerate() {
        alumni(&mut w, h, schools.len() - k);
    }
    for _ in 0..60 {
        w.year += 1;
        climb(&mut w);
    }
    let (bottom, top) = (&w.high_schools[schools[0]], &w.high_schools[*schools.last().unwrap()]);
    assert!(bottom.prestige > bottom.chain.start + 0.05, "the old bottom climbed: {}", bottom.prestige);
    assert!(top.prestige < top.chain.start - 0.03, "the old top fell: {}", top.prestige);
    for &h in &schools {
        let x = &w.high_schools[h];
        assert!((x.prestige - x.chain.start).abs() <= CLIMB_SWING * CLIMB_CAP + 1e-9, "never far from its name");
        assert_eq!(x.chain.years.len(), 60);
    }
    assert!((mean(&w, &schools) - mean0).abs() < 0.05, "{mean0} -> {}", mean(&w, &schools));
}

#[test]
fn a_small_state_holds() {
    let few: Vec<(f64, f64)> = (0..CLIMB_MIN_SCHOOLS - 1).map(|k| (k as f64 / 10.0, (10 - k) as f64)).collect();
    assert!(state_form(&few).iter().all(Option::is_none));
}

#[test]
fn nobody_playing_means_nobody_moves() {
    let mut w = world();
    let schools = quiet_state(&mut w);
    let before: Vec<f64> = schools.iter().map(|&h| w.high_schools[h].prestige).collect();
    climb(&mut w);
    let after: Vec<f64> = schools.iter().map(|&h| w.high_schools[h].prestige).collect();
    assert_eq!(before, after, "ties keep today's order and today's places");
}

#[test]
fn old_players_count_by_where_they_play() {
    let mut w = world();
    let i = w.people.len();
    alumni(&mut w, 0, 1);
    w.people[i].stage = Stage::HighSchool;
    assert!(alumni_value(&w, &w.people[i]).is_none(), "a high schooler is no old player");
    let fcs = (0..w.programs.len()).find(|&c| w.programs[c].division == Division::FCS).unwrap();
    let p = &mut w.people[i];
    p.stage = Stage::College;
    p.college = Some(fcs);
    p.last_role = Some(PlayingTime::Backup);
    assert_eq!(alumni_value(&w, &w.people[i]), Some((0.3, false, false)));
    w.people[i].stage = Stage::Done;
    assert!(alumni_value(&w, &w.people[i]).is_none(), "out of football counts nothing");
}

#[test]
fn the_state_rules_and_move_ins() {
    let az = transfer_rule(
        "Transfers sit the first 50% of regular-season varsity games (since 2016), even with a residence change",
    );
    assert!(!az.move_exempt && az.sit_out == 0.5);
    let ga = transfer_rule(
        "Without bona fide move: 365 days ineligible at varsity. Bona fide whole-family move gives immediate eligibility.",
    );
    assert!(ga.move_exempt && ga.sit_out == 1.0);
    assert!((move_in_chance(0.0) - 0.1).abs() < 1e-9 && (move_in_chance(1.0) - 0.6).abs() < 1e-9);
    // Every real state's rule but Arizona's and Tennessee's lets a family move free him.
    let w = world();
    let strict: Vec<&str> = w.states.iter().filter(|s| !s.transfer.move_exempt).map(|s| s.code.as_str()).collect();
    assert_eq!(strict, vec!["AZ", "TN"], "Tennessee: later transfers sit even with a residence change");
}

#[test]
fn an_older_save_gets_its_starts_and_loads_without_the_chain() {
    let mut w = world();
    let h = 0;
    let mut json = serde_json::to_value(&w.high_schools[h]).unwrap();
    json.as_object_mut().unwrap().remove("chain");
    let old: crate::world::high_school::HighSchool = serde_json::from_value(json).unwrap();
    assert_eq!(old.chain.start, 0.0);
    w.high_schools[h] = old;
    high_school::chain_after_load(&mut w);
    assert_eq!(w.high_schools[h].chain.start, w.high_schools[h].prestige);
    let c = &w.high_schools[h].chain;
    assert_eq!((c.built, c.standing), (c.start, c.start), "its name is still the build's");
    let _ = Chain::new(0.5);
    // A state rule saved before move-ins reads as move exempt.
    let mut rule = serde_json::to_value(w.states[0].transfer).unwrap();
    rule.as_object_mut().unwrap().remove("move_exempt");
    let rule: high_school::TransferRule = serde_json::from_value(rule).unwrap();
    assert!(rule.move_exempt);
}

/// Every read of a world file fills the names of an older one, a tool's too:
/// a world played on without them lost every big name in a few Junes.
#[test]
fn reading_an_older_world_file_keeps_its_names() {
    let mut w = world();
    for h in w.high_schools.iter_mut() {
        (h.chain.built, h.chain.standing) = (0.0, 0.0);
    }
    let f = std::env::temp_dir().join(format!("afm-chain-{}.afmworld", std::process::id()));
    crate::save::write_world(&w, &f, "test", "", None).unwrap();
    let r = crate::save::read_world(&f).unwrap();
    std::fs::remove_file(&f).ok();
    assert!(r.high_schools.iter().any(|h| h.chain.built >= 0.75), "the state's big names");
    for h in &r.high_schools {
        assert_eq!((h.chain.built, h.chain.standing), (h.chain.start, h.chain.start), "{}", h.name);
    }
}

/// A season of `wins` in 10 games, with its playoff wins and a title.
fn season(year: i32, wins: u32, playoff_wins: u8, title: bool) -> HsSeason {
    serde_json::from_value(serde_json::json!({
        "year": year, "wins": wins + playoff_wins as u32, "losses": 10 - wins + (!title && playoff_wins > 0) as u32,
        "state_title": title, "coach": null, "points": [0, 0], "playoff_wins": playoff_wins,
    }))
    .unwrap()
}

/// Everybody's season `y` in a state: the lowest school wins its title, the
/// top one wins one game, the rest go 5-5.
fn play(w: &mut World, schools: &[usize], y: i32) {
    for &h in schools {
        let s = if h == schools[0] {
            season(y, 10, 4, true)
        } else if h == *schools.last().unwrap() {
            season(y, 1, 0, false)
        } else {
            season(y, 5, 0, false)
        };
        w.high_schools[h].seasons.push(s);
    }
}

#[test]
fn the_built_history_keeps_todays_names() {
    let mut w = world();
    let schools = quiet_state(&mut w);
    let names = |w: &World| schools.iter().map(|&h| w.high_schools[h].chain.start).collect::<Vec<_>>();
    let before = names(&w);
    let start = w.options.start_year;
    for y in start - 12..start {
        play(&mut w, &schools, y);
    }
    // The last June of the history and the first of the career: every season
    // behind them is the history's.
    for y in [start - 1, start] {
        w.year = y;
        climb(&mut w);
        assert_eq!(names(&w), before);
    }
}

#[test]
fn a_winner_builds_its_name_and_a_power_that_stops_winning_loses_its() {
    let mut w = world();
    let schools = quiet_state(&mut w);
    let (low, top) = (schools[0], *schools.last().unwrap());
    let (low0, top0) = (w.high_schools[low].prestige, w.high_schools[top].prestige);
    let big = |w: &World| schools.iter().filter(|&&h| w.high_schools[h].chain.start >= 0.75).count() as i32;
    let had = big(&w);
    w.year = w.options.start_year;
    let first = w.year;
    for k in 1..=20 {
        let y = w.year;
        play(&mut w, &schools, y);
        w.year = y + 1;
        let name = w.high_schools[low].chain.start;
        climb(&mut w);
        // A name moves a step a year, never at once.
        assert!(w.high_schools[low].chain.start - name <= NAME_STEP * (1.0 - name) + 1e-9);
        if k == 2 {
            let t = &w.high_schools[top].chain;
            assert!(t.start > top0 - 0.05, "two bad seasons leave a power its name: {}", t.start);
        }
        assert!((big(&w) - had).abs() <= 1, "the state keeps its big names: {had}, then {}", big(&w));
    }
    let (l, t) = (&w.high_schools[low], &w.high_schools[top]);
    assert!(l.prestige > low0 + 0.3, "the winner climbed: {low0} -> {}", l.prestige);
    assert!(t.prestige < top0 - 0.3, "the old power fell: {top0} -> {}", t.prestige);
    assert_eq!((l.chain.built, t.chain.built), (low0, top0), "the build's names are kept");
    assert!(high_school::chain_why(l, first + 1).starts_with("climbed"));
}
