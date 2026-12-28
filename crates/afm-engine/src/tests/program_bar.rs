//! The program's bar (lane PB1): the ladder, the 40/20 move, the means
//! drift, what each level keeps of its postseason and the replay on load.

use crate::same::Same;
use crate::world::bar::{self, Level, Rung};
use crate::world::data::Division;
use crate::world::hs_playoffs::Bracket;
use crate::world::program::{Post, ProgramSeason};
use crate::world::schedule::GameKind;
use crate::world::{World, WorldOptions};

fn tiny_world() -> World {
    World::empty(WorldOptions { scale: 0.004, ..Default::default() })
}

fn season(year: i32, wins: u32, losses: u32, post: Post, conf: bool, title: bool) -> ProgramSeason {
    ProgramSeason {
        year,
        wins,
        losses,
        conference_title: conf,
        national_title: title,
        coach: None,
        strength: 0.0,
        totals: Default::default(),
        conference_won: None,
        conference: None,
        division: Some(Division::FBS),
        points: [0, 0],
        share: None,
        vacated: 0,
        post,
        sides: None,
        rooms: None,
    }
}

#[test]
fn the_bar_moves_forty_percent_up_and_twenty_down_then_drifts_to_its_means() {
    assert_eq!(bar::moved(None, 3.0), 3.0);
    assert!((bar::moved(Some(2.0), 4.0) - 2.8).abs() < 1e-12);
    assert!((bar::moved(Some(2.0), 0.0) - 1.6).abs() < 1e-12);
    assert!((bar::drifted(2.8, Some(1.8)) - 2.7).abs() < 1e-12);
    assert_eq!(bar::drifted(2.8, None), 2.8);
}

#[test]
fn every_rung_has_its_own_count() {
    let mut seen = std::collections::HashSet::new();
    for i in 0..bar::RUNG_COUNT {
        let r = Rung::of(i);
        assert_eq!(r.index(), i, "{r:?}");
        assert!(seen.insert(r));
    }
    assert!(Rung::Wins10.open() && !Rung::Round(2).open() && !Rung::Title.open());
}

#[test]
fn a_postseason_keeps_its_bowl_title_game_and_deepest_round() {
    let mut p = Post::default();
    p.played(GameKind::Regular, None);
    assert_eq!(p, Post::default());
    p.played(GameKind::ConferenceTitle, None);
    p.played(GameKind::Playoff(1), Some(3));
    p.played(GameKind::Playoff(2), Some(2));
    assert_eq!(p, Post { bowl: true, title_game: true, playoff: Some(2), closed: false });
    let s = season(2025, 11, 3, p, true, false);
    let r = bar::reached_college(&s);
    for want in [Rung::Bowl, Rung::Winning, Rung::Wins9, Rung::Wins10, Rung::Wins11, Rung::TitleGame, Rung::Playoffs] {
        assert!(r.contains(&want), "{want:?} in {r:?}");
    }
    // The quarterfinal and every round before it, no further.
    assert!(r.contains(&Rung::Round(2)) && r.contains(&Rung::Round(5)) && !r.contains(&Rung::Round(1)));
    assert!(!r.contains(&Rung::Title));
}

#[test]
fn an_nfl_season_reads_its_round_and_division() {
    let row = |round, division_title| crate::world::nfl_year::NflTeamSeason {
        year: 2025,
        team: 0,
        wins: 12,
        losses: 5,
        ties: 0,
        coach: None,
        round,
        division_title,
        sides: None,
    };
    let champ = bar::reached_nfl(&row(5, true));
    assert!(champ.contains(&Rung::Title) && champ.contains(&Rung::Round(0)) && champ.contains(&Rung::DivisionTitle));
    // Out in the divisional round (a bye or a wild card win): two from the end.
    let out = bar::reached_nfl(&row(2, false));
    assert!(out.contains(&Rung::Round(2)) && !out.contains(&Rung::Round(1)) && out.contains(&Rung::Playoffs));
    assert_eq!(bar::reached_nfl(&row(0, false)), vec![Rung::Winning]);
}

#[test]
fn a_high_school_bracket_notes_each_seeds_deepest_round() {
    // Six teams in three rounds: the top two seeds have byes.
    let mut b = Bracket::new(0, "6A".into(), vec![10, 11, 12, 13, 14, 15], 3, false);
    assert_eq!(b.reach, vec![2; 6]);
    // The better seed wins every game (each game lists him first).
    let first = b.games();
    b.advance(&first);
    // Seeds 1-4 are in the semifinals (two by byes), 5 and 6 went out.
    assert_eq!(&b.reach[..4], &[1, 1, 1, 1]);
    assert_eq!(&b.reach[4..], &[2, 2]);
    let semis: Vec<(u32, u32)> = b.games();
    b.advance(&semis);
    assert_eq!(&b.reach[..2], &[0, 0]);
    let fin = b.games();
    b.advance(&fin);
    assert_eq!(b.champion, 10);
}

#[test]
fn a_division_books_its_ladder_marks_and_bars() {
    let mut w = tiny_world();
    let fbs: Vec<usize> = (0..w.programs.len()).filter(|&p| w.programs[p].division == Division::FBS).collect();
    assert!(fbs.len() >= 40, "{} FBS programs", fbs.len());
    let champ = fbs[0];
    let n = fbs.len() as f64;
    for year in [2024, 2025] {
        for (k, &p) in fbs.iter().enumerate() {
            let (post, w_, l) = if p == champ {
                (Post { bowl: true, playoff: Some(0), ..Default::default() }, 13, 1)
            } else if k < 20 {
                (Post { bowl: true, ..Default::default() }, 8, 5)
            } else {
                (Post::default(), 4, 8)
            };
            // The champion slips to a bowl the second season.
            let (post, w_) =
                if p == champ && year == 2025 { (Post { bowl: true, ..Default::default() }, 8) } else { (post, w_) };
            let title = p == champ && year == 2024;
            w.programs[p].seasons.push(season(year, w_, l, post, false, title));
        }
        bar::book_college(&mut w, year);
    }
    let worths = w.bars.worths(Level::College(Division::FBS), 2024);
    // One champion in n teams: -log2(1/n).
    assert!((worths[Rung::Title.index()].unwrap() - n.same_log2()).abs() < 1e-9);
    // A bowl: 20 of n each season, read over both seasons in 2025.
    let bowl = w.bars.worths(Level::College(Division::FBS), 2025)[Rung::Bowl.index()].unwrap();
    assert!((bowl - -(40.0 / (2.0 * n)).same_log2()).abs() < 1e-9, "{bowl}");
    let b = &w.bars.college[champ];
    assert_eq!(b.seasons.len(), 2);
    let first = b.seasons[0];
    assert_eq!(first.bar, None);
    assert!((f64::from(first.mark) - n.same_log2()).abs() < 1e-5);
    // The second season sets out from the first's mark, moves 20% down
    // toward the bowl and drifts toward its means.
    let second = b.seasons[1];
    assert_eq!(second.bar, Some(first.mark));
    let means = f64::from(second.means.expect("means"));
    let want = bar::drifted(bar::moved(Some(f64::from(first.mark)), f64::from(second.mark)), Some(means));
    assert!((f64::from(b.bar.unwrap()) - want).abs() < 1e-4);
    // Booking a season again replaces it.
    let before = w.bars.clone();
    bar::book_college(&mut w, 2025);
    assert_eq!(w.bars, before);
    // A file from before the store replays the same bars on load.
    w.bars = Default::default();
    bar::after_load(&mut w);
    assert_eq!(w.bars.college, before.college);
}
