//! Each linebacker job is rated by what the games show it pays
//! (`spots::spot_rating`, `data/spot_values.csv`), and a staff seats its
//! three by what a job is worth over a game (`spots::job_worth`).

use crate::attributes::{Attr, Attributes};
use crate::game::flow::seating;
use crate::game::synthetic::synthetic_league;
use crate::player::Level;
use crate::positions::{Position, overall_for};
use crate::rng::Rng;
use crate::same::Same;
use crate::spots::{Spot, best_order, job_worth, spot_rating, spot_ratings};

const JOBS: [Spot; 3] = [Spot::MLB, Spot::OLB, Spot::SAM];

fn random_man(rng: &mut Rng) -> (Attributes, f64, f64) {
    let mut a = Attributes::filled(60.0);
    for x in Attr::ALL {
        a.set(x, rng.range(30.0, 95.0));
    }
    (a, rng.range(200.0, 260.0), rng.range(70.0, 77.0))
}

#[test]
fn every_spot_reads_the_same_one_by_one_and_all_at_once() {
    let mut rng = Rng::new(5);
    for _ in 0..200 {
        let (a, w, h) = random_man(&mut rng);
        let all = spot_ratings(&a, w, h);
        for s in Spot::ALL {
            assert_eq!(all[s.index()], spot_rating(s, &a, w, h), "{s:?}");
        }
    }
}

#[test]
fn a_job_is_rated_in_the_points_of_his_overall() {
    let mut rng = Rng::new(6);
    for _ in 0..50 {
        let (a, w, h) = random_man(&mut rng);
        // Every rating up a point is a point more at every job.
        let mut b = a;
        for x in Attr::ALL {
            b.set(x, a.get(x) + 4.0);
        }
        for s in JOBS {
            let gain = spot_rating(s, &b, w, h) - spot_rating(s, &a, w, h);
            assert!((gain - 4.0).abs() < 0.01, "{s:?} gains {gain:.3} on 4 points everywhere");
        }
    }
    // One scale for the three jobs: a level's linebackers read as good at one
    // as at the next, and near their overall. The class sim's men, whom the
    // file's base is set on, sit within a point of it; the synthetic men's
    // skills are spread differently, so they get four.
    for level in [Level::HS, Level::FBS, Level::NFL] {
        let teams = synthetic_league(level, 16, 9);
        let men: Vec<_> = teams.iter().flat_map(|t| t.players.iter().filter(|p| p.position == Position::LB)).collect();
        let off = JOBS.map(|s| {
            men.iter().map(|p| p.spot_r[s.index()] - overall_for(Position::LB, &p.attrs)).sum::<f64>()
                / men.len() as f64
        });
        assert!(off.iter().all(|x| x.abs() < 4.0), "{level:?}: {off:.2?} from their overall");
        let (lo, hi) = off.iter().fold((f64::MAX, f64::MIN), |(l, h), &x| (l.min(x), h.max(x)));
        assert!(hi - lo < 1.5, "{level:?}: the jobs' scales are apart, {off:.2?}");
    }
}

#[test]
fn the_best_linebacker_is_not_the_sam() {
    // The Mike plays every snap, the Will most, a 4-3's Sam about one in
    // four.
    assert_eq!(job_worth(Spot::MLB), 1.0);
    assert!(job_worth(Spot::OLB) < 1.0 && job_worth(Spot::OLB) > 0.5);
    assert!(job_worth(Spot::SAM) < 0.5 * job_worth(Spot::OLB));
    // The best man reads a point better at Sam than anywhere: he still
    // plays every down, and the third man is the Sam.
    let men = [[80.0, 80.0, 81.0], [72.0, 72.0, 71.0], [66.0, 66.0, 65.0]];
    let order =
        best_order(&[0, 1, 2], &JOBS, &|i, s| job_worth(s) * men[i][JOBS.iter().position(|j| *j == s).unwrap()]);
    assert_eq!(order[2], Some(2), "{order:?}");
    // On game day: no staff's best linebacker by a clear margin is its Sam.
    let mut read = 0;
    for level in [Level::HS, Level::FBS, Level::NFL] {
        for t in synthetic_league(level, 32, 11) {
            let mut v: Vec<(f64, u32)> = t
                .players
                .iter()
                .filter(|p| p.position == Position::LB)
                .map(|p| (overall_for(Position::LB, &p.attrs), p.id))
                .collect();
            v.sort_by(|a, b| b.0.same_cmp(&a.0));
            let seats = seating(&t, level);
            if v[0].0 - v[2].0 > 6.0 && seats.at("SAM", 0).is_some() {
                read += 1;
                assert_ne!(seats.at("SAM", 0), Some(v[0].1), "{level:?} {}: the best man at Sam", t.name);
            }
        }
    }
    assert!(read > 10, "{read} teams to read");
}
