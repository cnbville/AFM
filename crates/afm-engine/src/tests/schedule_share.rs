//! A season's record read against who a program played (the Group of 5's
//! name, Cain 2026-12-09; `world/schedule_share.rs`).

use crate::world::data::Division;
use crate::world::program::{self, ProgramSeason};
use crate::world::schedule_share::{self, Game, Model};

/// Two six-team conferences of one division, each a round robin won in
/// rank order (records 5-0 to 0-5) with the winner at home in every other
/// game, then each team against the other conference's team of its rank
/// on a neutral field: the strong conference wins five of the six.
/// Program ids: strong 0-5, weak 6-11.
fn two_conferences() -> (Vec<Game>, Vec<(Division, &'static str)>) {
    let mut games = Vec::new();
    for base in [0, 6] {
        for k in 0..6 {
            for j in k + 1..6 {
                let (home, away) = if (k + j) % 2 == 0 { (k, j) } else { (j, k) };
                games.push(Game { home: base + home, away: base + away, neutral: false, home_won: home == k });
            }
        }
    }
    for k in 0..6 {
        games.push(Game { home: k, away: 6 + k, neutral: true, home_won: k < 5 });
    }
    let leagues = (0..12).map(|t| (Division::FBS, if t < 6 { "Strong" } else { "Weak" })).collect();
    (games, leagues)
}

fn record(games: &[Game], t: usize) -> (u32, u32) {
    let mut out = (0, 0);
    for g in games.iter().filter(|g| g.home == t || g.away == t) {
        if (g.home == t) == g.home_won {
            out.0 += 1;
        } else {
            out.1 += 1;
        }
    }
    out
}

#[test]
fn the_same_record_reads_higher_against_a_stronger_schedule() {
    let (games, leagues) = two_conferences();
    // The strong conference's second team and the weak one's champion are
    // both 5-1, each beaten only by the strong champion.
    assert_eq!(record(&games, 1), (5, 1));
    assert_eq!(record(&games, 6), (5, 1));
    let fit = schedule_share::fit(&games, &leagues);
    let share = |t: usize| fit.share[t].unwrap();
    assert!(share(1) > share(6) + 0.1, "strong 5-1 {:.3}, weak 5-1 {:.3}", share(1), share(6));
    // The research script's own fit of the same games
    // (`data/real-world/scripts/schedule_share.py` at the same spreads).
    for (t, real) in [(0, 0.843407), (1, 0.777146), (6, 0.607564), (11, 0.226178)] {
        assert!((share(t) - real).abs() < 1e-5, "program {t}: {:.6} against the script's {real}", share(t));
    }
    assert!((fit.home + 0.449689).abs() < 1e-5, "home field {:.6}", fit.home);
    // Rank for rank the strong conference reads higher (its last team lost
    // to the weak one's last).
    for k in 0..5 {
        assert!(share(k) > share(6 + k), "rank {k}: {:.3} against {:.3}", share(k), share(6 + k));
    }
    // A division's shares average one half.
    let mean = (0..12).map(share).sum::<f64>() / 12.0;
    assert!((mean - 0.5).abs() < 1e-12, "mean share {mean}");
    // Unbeaten and winless teams stay inside the scale.
    assert_eq!(record(&games, 0), (6, 0));
    assert_eq!(record(&games, 5), (0, 6));
    assert!(share(0) < 0.97 && share(0) > share(1), "unbeaten {:.3}", share(0));
    assert!(share(5) > 0.03, "winless strong team {:.3}", share(5));
}

#[test]
fn the_fit_sits_at_the_posteriors_peak() {
    let (mut games, leagues) = two_conferences();
    // Home games and an upset so the home field has something to read.
    games.push(Game { home: 7, away: 2, neutral: false, home_won: true });
    games.push(Game { home: 3, away: 8, neutral: false, home_won: true });
    let model = Model::new(&games, &leagues);
    let x = model.solve();
    let (grad, _) = model.gradient(&x);
    let worst = grad.iter().fold(0.0f64, |m, g| m.max(g.abs()));
    assert!(worst < 1e-9, "slope at the peak {worst:e}");
    // The slope is the posterior's own: checked against small moves.
    let probe: Vec<f64> = (0..model.size()).map(|k| 0.1 * ((k * 7 % 11) as f64 - 5.0)).collect();
    let (g, _) = model.gradient(&probe);
    for k in [0, 3, 7, model.size() - 1] {
        let mut up = probe.clone();
        let mut down = probe.clone();
        up[k] += 1e-6;
        down[k] -= 1e-6;
        let numeric = (model.objective(&up) - model.objective(&down)) / 2e-6;
        assert!((numeric - g[k]).abs() < 1e-6, "parameter {k}: {numeric} against {}", g[k]);
    }
    // Every game a home win between equals reads as a home field.
    let even: Vec<Game> =
        (0..20).map(|k| Game { home: k % 4, away: (k + 1 + k / 4) % 4, neutral: false, home_won: true }).collect();
    let fit = schedule_share::fit(&even, &[(Division::FBS, "One"); 4]);
    assert!(fit.home > 0.5, "home field {:.3}", fit.home);
}

#[test]
fn independents_are_conferences_of_their_own_and_divisions_read_apart() {
    let leagues = [
        (Division::FBS, "Independent"),
        (Division::FBS, "Independent"),
        (Division::FBS, "Big Ten"),
        (Division::FCS, "Big Ten"),
        (Division::FBS, "Big Ten"),
        (Division::FCS, "Big Sky"),
    ];
    let games: Vec<Game> = (0..6)
        .flat_map(|a| (a + 1..6).map(move |b| Game { home: a, away: b, neutral: false, home_won: (a + b) % 3 != 0 }))
        .collect();
    let model = Model::new(&games, &leagues);
    // Two independents, the FBS Big Ten, an FCS league that shares its name, the Big Sky.
    assert_eq!(model.groups.len(), 5);
    assert_ne!(model.group[0], model.group[1]);
    assert_eq!(model.group[2], model.group[4]);
    assert_ne!(model.group[2], model.group[3]);
    // Each division's shares average one half on their own.
    let fit = schedule_share::fit(&games, &leagues);
    let mean = |d: Division| {
        let v: Vec<f64> = (0..6).filter(|&t| leagues[t].0 == d).map(|t| fit.share[t].unwrap()).collect();
        v.iter().sum::<f64>() / v.len() as f64
    };
    assert!((mean(Division::FBS) - 0.5).abs() < 1e-12);
    assert!((mean(Division::FCS) - 0.5).abs() < 1e-12);
    // A program with no game has no share.
    let fit = schedule_share::fit(&games[..1], &leagues);
    assert!(fit.share[0].is_some() && fit.share[5].is_none());
}

fn season(year: i32, wins: u32, losses: u32, share: Option<f64>) -> ProgramSeason {
    ProgramSeason {
        year,
        wins,
        losses,
        conference_title: false,
        national_title: false,
        coach: None,
        strength: 0.0,
        totals: Default::default(),
        conference_won: None,
        conference: None,
        division: Some(Division::FBS),
        points: [0, 0],
        share,
        vacated: 0,
        post: Default::default(),
        sides: None,
        rooms: None,
    }
}

#[test]
fn the_lived_name_reads_each_seasons_share() {
    let w = crate::world::World::empty(crate::world::WorldOptions {
        scale: 0.02,
        history_years: 0,
        start_year: 2030,
        ..Default::default()
    });
    let j = (0..w.programs.len()).find(|&j| w.programs[j].division == Division::FBS).unwrap();
    // Twenty 11-1 seasons against a weak schedule read as the share.
    let mut weak = w.programs[j].clone();
    weak.legacy = 0.3;
    weak.seasons = (2006..=2025).map(|y| season(y, 11, 1, Some(0.7))).collect();
    let read = program::season_score(Division::FBS, 0.7, false, false);
    assert!((program::lived(&weak, 2025, None) - read).abs() < 1e-12);
    // An older file's season, with no share kept, reads its plain win share.
    let mut old = weak.clone();
    old.seasons = (2006..=2025).map(|y| season(y, 11, 1, None)).collect();
    let plain = program::season_score(Division::FBS, 11.0 / 12.0, false, false);
    assert!((program::lived(&old, 2025, None) - plain).abs() < 1e-12);
    assert!(program::lived(&weak, 2025, None) < program::lived(&old, 2025, None));
}
