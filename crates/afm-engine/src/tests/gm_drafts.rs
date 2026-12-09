//! GAPS, "GMs are never judged on their drafts": the owner's trust reads the
//! class his GM drafted three years ago as the league graded it again, and
//! only a class that was his.

use crate::world::pro::office;
use crate::world::scouting::grades::{ClubGrade, DraftGrades};
use crate::world::{World, WorldOptions};

fn world() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

fn graded(club: u16, later: u8) -> ClubGrade {
    ClubGrade { club, desks: Vec::new(), weekend: None, weekend_rank: None, later: Some(later), later_rank: None }
}

#[test]
fn the_owner_reads_his_gms_class_three_years_on() {
    let mut w = world();
    let year = w.year;
    // The class of three drafts ago: club 0 re-graded A+, club 1 F, club 2
    // a B- (the middle), club 3 F but drafted before its GM came.
    w.scouting.grades.drafts.push(DraftGrades {
        year: year - 3,
        men: Vec::new(),
        clubs: vec![graded(0, 0), graded(1, 12), graded(2, 5), graded(3, 12)],
        regraded: true,
    });
    for t in 0..3 {
        w.clubs[t].office.gm.since = year - 6;
    }
    // Hired on the Black Monday after the season that bears that draft's
    // year: the draft came before him.
    w.clubs[3].office.gm.since = year - 3;
    assert!(office::draft_trust(&w, 0) > 0.09, "an A+ class earns the GM trust");
    assert!(office::draft_trust(&w, 1) < -0.13, "an F class costs him");
    assert_eq!(office::draft_trust(&w, 2), 0.0, "a class at the middle is neither");
    assert_eq!(office::draft_trust(&w, 3), 0.0, "the last regime's class is not his");
    assert_eq!(office::his_regrade(&w, 1), Some(12));
    assert_eq!(office::his_regrade(&w, 3), None);
    // A class not yet graded again counts for nothing.
    w.scouting.grades.drafts[0].regraded = false;
    assert_eq!(office::draft_trust(&w, 0), 0.0);
}

#[test]
fn a_gms_first_draft_is_the_one_after_his_hire() {
    let mut w = world();
    let year = w.year;
    w.clubs[0].office.gm.since = year;
    let gm = &w.clubs[0].office.gm;
    assert!(!gm.drafted(year), "the April before his January hire was not his");
    assert!(gm.drafted(year + 1));
}
