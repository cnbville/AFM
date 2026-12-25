//! College leagues rotate their opponents and home sites as the real ones
//! do (long-run gap 8): over every real league's format since 1984 and
//! every plain size, nobody waits longer than the rotation needs, the next
//! game is at the other school, and it goes on through a member that joins
//! or leaves, a save and a load.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::calendar::YearDates;
use crate::calendar::data::RIVALRIES;
use crate::world::data::LEAGUE_FORMS;
use crate::world::deals;
use crate::world::league_rota::{Form, Meetings, Pair, army_navy, form, pair, remember, season_games};
use crate::world::league_rules;
use crate::world::schedule::{self, GameKind};
use crate::world::{World, WorldOptions};

/// A world with the members of 2025.
fn world() -> World {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, ..Default::default() });
    move_on(&mut w, 2025);
    w
}

fn id(w: &World, name: &str) -> usize {
    w.programs.iter().position(|p| p.real_name == name).unwrap_or_else(|| panic!("no program {name}"))
}

/// Whether two schools' rivalry is played at a neutral site.
fn neutral(w: &World, a: usize, b: usize) -> bool {
    let (a, b) = (&w.programs[a].real_name, &w.programs[b].real_name);
    RIVALRIES.iter().any(|r| r.neutral.is_some() && ((r.a == a && r.b == b) || (r.a == b && r.b == a)))
}

/// Forty seasons of a league in one format: each pair's seasons and hosts,
/// with every season's opponents and home games checked. `games`: each
/// member's count in a season.
/// `missing`: the yearly games that may give way, when uneven divisions
/// can't fit them all.
fn play(
    w: &World,
    members: &[usize],
    games: &dyn Fn(i32) -> Vec<u32>,
    form: &Form,
    missing: usize,
    what: &str,
) -> BTreeMap<Pair, Vec<(i32, usize)>> {
    let mut met = Meetings::new();
    let mut seen: BTreeMap<Pair, Vec<(i32, usize)>> = BTreeMap::new();
    for season in 2100..2140 {
        let games = games(season);
        let legs = season_games(w, members, &games, form, season, &met, 7);
        let mut count: HashMap<usize, (u32, i32)> = HashMap::new();
        let mut pairs = BTreeSet::new();
        for &(h, a) in &legs {
            assert!(pairs.insert(pair(h, a)), "{what}: a pair plays once");
            let site = if neutral(w, h, a) { 0 } else { 1 };
            let c = count.entry(h).or_default();
            (c.0, c.1) = (c.0 + 1, c.1 + site);
            let c = count.entry(a).or_default();
            (c.0, c.1) = (c.0 + 1, c.1 - site);
        }
        // Everyone plays its own count.
        for (m, &want) in members.iter().zip(&games) {
            let n = count.get(m).map_or(0, |c| c.0);
            assert_eq!(n, want, "{what} {season}: {} plays {n} of {want}", w.programs[*m].real_name);
        }
        assert!(count.values().all(|c| c.1.abs() <= 1), "{what} {season}: home and road games");
        let gone = form.yearly.iter().filter(|p| !pairs.contains(p)).count();
        assert!(gone <= missing, "{what} {season}: {gone} yearly games missing");
        for (h, a) in legs {
            seen.entry(pair(h, a)).or_default().push((season, h));
            remember(&mut met, season, (h, a), neutral(w, h, a));
        }
    }
    seen
}

/// The longest any pair waited between games (the first season to its
/// first game included), and the longest until both had hosted.
fn waits(w: &World, members: &[usize], seen: &BTreeMap<Pair, Vec<(i32, usize)>>) -> (i32, i32) {
    let (mut wait, mut sites) = (0, 0);
    for (k, &a) in members.iter().enumerate() {
        for &b in &members[k + 1..] {
            if army_navy(w, a, b) {
                continue;
            }
            let Some(games) = seen.get(&pair(a, b)) else { return (i32::MAX, i32::MAX) };
            wait = wait.max(games[0].0 - 2099);
            wait = games.windows(2).map(|g| g[1].0 - g[0].0).max().unwrap_or(0).max(wait);
            for h in [a, b] {
                let at: Vec<i32> = games.iter().filter(|g| g.1 == h).map(|g| g.0).collect();
                sites = at.windows(2).map(|g| g[1] - g[0]).max().unwrap_or(40).max(sites);
            }
        }
    }
    (wait, sites)
}

/// The longest wait a rotation needs: each member goes round its other
/// opponents with the games its yearly ones leave, two seasons at a time
/// when a game is home and away.
fn needed(members: &[usize], games: &[u32], form: &Form) -> i32 {
    let need = |(&m, &games): (&usize, &u32)| {
        let yearly = form.yearly.iter().filter(|p| p.0 == m || p.1 == m).count() as i32;
        let (others, slots) = (members.len() as i32 - 1 - yearly, games as i32 - yearly);
        if others == 0 {
            return 1;
        }
        let round = (others + slots - 1) / slots;
        if form.single { round } else { 2 * round - 1 }
    };
    members.iter().zip(games).map(need).max().unwrap_or(1)
}

/// A format's counts in any season: with one member short to come out even,
/// a different one each season.
fn turns(games: &[u32], season: i32) -> Vec<u32> {
    let most = games.iter().copied().max().unwrap_or(0);
    let mut out = games.to_vec();
    if games.iter().filter(|&&g| g + 1 == most).count() == 1 {
        out.fill(most);
        out[season as usize % games.len()] -= 1;
    }
    out
}

/// A world in 1983, and its real moves up to a season.
fn past() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 42, ..Default::default() })
}

fn move_on(w: &mut World, year: i32) {
    while w.year < year {
        w.year += 1;
        w.dates = YearDates::new(w.year);
        crate::world::program::apply_history(w);
    }
}

/// Every real league with a format on file, with its real members in each
/// season its members or its format changed, and leagues of every size
/// with no format.
#[test]
fn every_leagues_rotation_keeps_real_waits() {
    let mut w = past();
    let leagues: BTreeSet<&str> = LEAGUE_FORMS.iter().map(|r| r.league.as_str()).collect();
    let mut last: HashMap<&str, (Vec<usize>, BTreeSet<Pair>, bool)> = HashMap::new();
    let (mut tried, mut sizes) = (0, BTreeSet::new());
    for season in 1984..=2026 {
        move_on(&mut w, season);
        for &league in &leagues {
            let on = |p: &&crate::world::program::Program| p.conference == league && p.fields_games(season);
            let members: Vec<usize> = w.programs.iter().filter(on).map(|p| p.id).collect();
            if members.len() < 4 {
                continue;
            }
            let games = league_rules::games(&w, league, &members, season);
            let mut form = form(&w, league, &members, &games, season);
            // The rotation on its own, past the seasons already announced.
            form.published.clear();
            let now = (members.clone(), form.yearly.clone(), form.single);
            if last.get(league) == Some(&now) {
                continue;
            }
            last.insert(league, now);
            // Divisions of different sizes have different numbers of games
            // left for each other, so a few of the smaller one's give way.
            let within = |m: &usize| form.yearly.iter().filter(|p| p.0 == *m || p.1 == *m).count();
            let uneven = members.iter().map(within).max() != members.iter().map(within).min();
            let what = format!("{league} {season} ({} schools, {} games)", members.len(), games[0]);
            let by_year = |y| turns(&games, y);
            let (wait, sites) = waits(&w, &members, &play(&w, &members, &by_year, &form, 3 * uneven as usize, &what));
            let need = needed(&members, &games, &form);
            println!("{what}, {} yearly: waits {wait} of {need}, home and away in {sites}", form.yearly.len());
            assert!(wait <= need + if form.single { 1 } else { 2 }, "{what}: a pair waited {wait}, needed {need}");
            sizes.insert(members.len());
            tried += 1;
        }
    }
    println!("{tried} real leagues of {sizes:?} schools");
    assert!(tried >= 100, "{tried} real leagues tried");
    for n in 4..=24 {
        for single in [false, true] {
            let members: Vec<usize> = (0..n).collect();
            let games = (n as u32 - 1).min(if n > 16 { 9 } else { 8 });
            let mut games = vec![games; n];
            games[0] -= games.iter().sum::<u32>() % 2;
            let form = Form { single, ..Default::default() };
            let what = format!("{n} schools, single {single}");
            let (wait, _) = waits(&w, &members, &play(&w, &members, &|y| turns(&games, y), &form, 0, &what));
            assert!(wait <= needed(&members, &games, &form) + 2, "{what}: a pair waited {wait}");
        }
    }
}

/// The world's own seasons, one after another as the clock builds them.
fn seasons(w: &mut World, years: i32) -> BTreeMap<Pair, Vec<(i32, usize)>> {
    let mut seen: BTreeMap<Pair, Vec<(i32, usize)>> = BTreeMap::new();
    for _ in 0..years {
        let next = w.year + 1;
        move_on(w, next);
        w.college_prev = w.college.take();
        w.college = Some(crate::world::college::new_season(w));
        for g in w.college.as_ref().unwrap().games.iter().filter(|g| g.conference) {
            seen.entry(pair(g.home, g.away)).or_default().push((w.year, g.home));
        }
    }
    seen
}

/// The SEC's published format from 2026: three yearly opponents, everyone
/// else every other year, home and away in four. Alabama and LSU rotate;
/// Alabama and Auburn never miss a year. No league plays a game short.
#[test]
fn the_world_rotates_its_leagues_season_by_season() {
    let mut w = world();
    let first = w.year + 1;
    let seen = seasons(&mut w, 8);
    let sec: Vec<usize> = w.programs.iter().filter(|p| p.conference == "SEC").map(|p| p.id).collect();
    assert_eq!(sec.len(), 16);
    for (k, &a) in sec.iter().enumerate() {
        for &b in &sec[k + 1..] {
            let name = format!("{} and {}", w.programs[a].real_name, w.programs[b].real_name);
            let games = &seen[&pair(a, b)];
            assert!(games[0].0 <= first + 1, "{name} first meet in {}", games[0].0);
            assert!(games.windows(2).all(|g| g[1].0 - g[0].0 <= 2), "{name}: {games:?}");
            let hosted: BTreeSet<usize> = games.iter().filter(|g| g.0 < first + 4).map(|g| g.1).collect();
            assert_eq!(hosted.len(), 2, "{name} host in four years: {games:?}");
        }
    }
    let years = |a: &str, b: &str| seen[&pair(id(&w, a), id(&w, b))].len();
    assert_eq!(years("Alabama", "Auburn"), 8);
    assert_eq!(years("Alabama", "LSU"), 4);
    // The listed rivalry keeps its name and trophy when it's played.
    let (bama, lsu) = (id(&w, "Alabama"), id(&w, "LSU"));
    let cs = [w.college_prev.as_ref().unwrap(), w.college.as_ref().unwrap()];
    let game = cs.iter().flat_map(|c| &c.games).find(|g| g.involves(bama) && g.involves(lsu)).unwrap();
    assert!(game.rivalry.is_some());
    for c in cs {
        for p in w.programs.iter().filter(|p| p.fields_games(c.year)) {
            let n = c.games.iter().filter(|g| g.conference && g.involves(p.id)).count() as u32;
            let want = deals::conference_games(&w, p.id, c.year);
            assert_eq!(n, want, "{} ({}) {}", p.real_name, p.conference, c.year);
        }
    }
}

/// A school that joins meets every member soon, the members keep their
/// turns, and one that leaves is no longer on the league's schedule. Army
/// and Navy play their own game beside eight league games each.
#[test]
fn a_league_rotates_on_when_its_members_change() {
    let mut w = world();
    seasons(&mut w, 3);
    let (miami, kentucky) = (id(&w, "Miami (FL)"), id(&w, "Kentucky"));
    w.programs[miami].conference = "SEC".into();
    w.programs[kentucky].conference = "Big Ten".into();
    let from = w.year + 1;
    let seen = seasons(&mut w, 4);
    let sec: Vec<usize> = w.programs.iter().filter(|p| p.conference == "SEC").map(|p| p.id).collect();
    for (k, &a) in sec.iter().enumerate() {
        for &b in &sec[k + 1..] {
            let games = seen.get(&pair(a, b)).map_or(&[][..], |g| &g[..]);
            let name = format!("{} and {}", w.programs[a].real_name, w.programs[b].real_name);
            assert!(games.first().is_some_and(|g| g.0 <= from + 2), "{name}: {games:?}");
            assert!(games.windows(2).all(|g| g[1].0 - g[0].0 <= 3), "{name}: {games:?}");
        }
        assert!(!seen.contains_key(&pair(a, kentucky)));
    }
    let cs = w.college.as_ref().unwrap();
    let (army, navy) = (id(&w, "Army"), id(&w, "Navy"));
    assert_eq!(w.programs[army].conference, w.programs[navy].conference);
    for p in [army, navy] {
        let mine: Vec<_> = cs.games.iter().filter(|g| g.involves(p) && g.kind == GameKind::Regular).collect();
        assert_eq!(mine.iter().filter(|g| g.conference).count(), 8);
        assert_eq!(mine.iter().filter(|g| g.involves(army) && g.involves(navy)).count(), 1);
        assert_eq!(mine.len(), 12);
    }
}

/// Saved and loaded, the next season comes out the same; a file from
/// before the rotation goes on from the season it holds.
#[test]
fn the_rotation_survives_a_save_and_a_load() {
    let mut w = world();
    seasons(&mut w, 3);
    deals::top_up(&mut w);
    let (next, dates) = (w.year + 1, YearDates::new(w.year + 1));
    let league = |games: Vec<schedule::Game>| -> Vec<(usize, usize)> {
        let mut v: Vec<_> = games.iter().filter(|g| g.conference).map(|g| (g.home, g.away)).collect();
        v.sort_unstable();
        v
    };
    let want = league(schedule::build(&w, next, &dates));
    let known = w.college.as_ref().unwrap().met.len();
    assert!(known > 1000, "{known} pairs remembered");
    let saved = |w: &World, name: &str| {
        let f = std::env::temp_dir().join(format!("afm-league-rota-{name}-{}.afmworld", std::process::id()));
        crate::save::write_world(w, &f, "test", "", None).unwrap();
        let r = crate::save::read_world(&f).unwrap();
        let _ = std::fs::remove_file(&f);
        r
    };
    let dated = |w: &World| -> Vec<_> {
        schedule::build(w, next, &dates).iter().map(|g| (g.date, g.home, g.away, g.conference)).collect()
    };
    let r = saved(&w, "new");
    assert_eq!(dated(&r), dated(&w));
    assert_eq!(r.college.as_ref().unwrap().met, w.college.as_ref().unwrap().met);
    assert_eq!(league(schedule::build(&r, next, &dates)), want);

    // An older file has no memory (an empty one isn't written), only the
    // seasons it holds.
    w.college.as_mut().unwrap().met.clear();
    let w = saved(&w, "old");
    let c = w.college.as_ref().unwrap();
    assert!(c.met.is_empty());
    let held: BTreeSet<Pair> = c.games.iter().filter(|g| g.conference).map(|g| pair(g.home, g.away)).collect();
    let sec: BTreeSet<usize> = w.programs.iter().filter(|p| p.conference == "SEC").map(|p| p.id).collect();
    let after: BTreeSet<Pair> =
        league(schedule::build(&w, next, &dates)).into_iter().map(|(h, a)| pair(h, a)).collect();
    // Every SEC pair that sat out the season the file holds plays now.
    for &a in &sec {
        for &b in sec.range(a + 1..) {
            assert!(held.contains(&(a, b)) || after.contains(&(a, b)), "{a} and {b} sit out twice running");
        }
    }
}
