//! The university's support for its athletic department (logic lane L2):
//! each Group of 5 and FCS university gives its own yearly sum, so a
//! department spends what it earns plus what it is given and a level's
//! budgets spread like the NCAA's, where the support used to fill every
//! department's other sports up to one floor.

use super::legacy::seat;
use crate::same::Same;
use crate::world::World;
use crate::world::data::Division;
use crate::world::finance::college::{self, Dept, INCOME, SCHOLARSHIPS, STUDENT_FEES, SUPPORT, TRAVEL};
use crate::world::finance::data::college_index;
use crate::world::finance::schools;

/// A college seat with its books open.
fn world() -> World {
    let mut w = seat("college");
    crate::world::finance::ensure(&mut w);
    w
}

/// Every program of a tier with books, but your own (your athletic
/// director's raises move your lines).
fn tier(w: &World, t: u8) -> Vec<usize> {
    let mine = w.seat.and_then(|s| s.program);
    (0..w.programs.len())
        .filter(|&p| Some(p) != mine && w.programs[p].plays(w.year))
        .filter(|&p| w.finance.college.get(p).is_some_and(|d| d.budget.year != 0))
        .filter(|&p| college::tier(w, p, w.finance.college[p].budget.year) == t)
        .collect()
}

/// The year's income without the university's support, the support and
/// the whole budget.
fn read(w: &World, p: usize) -> (f64, f64, f64) {
    let b = &w.finance.college[p].budget;
    (b.sum(0..INCOME) - b.l[SUPPORT] as f64, b.l[SUPPORT] as f64, Dept::costs(b))
}

#[test]
fn group_of_5_and_fcs_budgets_spread_with_their_universities() {
    let mut w = world();
    for (t, wide) in [(1u8, 1.25), (2, 1.3)] {
        let list = tier(&w, t);
        assert!(list.len() > 40, "tier {t}: departments with books ({})", list.len());
        let mut rows = Vec::new();
        for &p in &list {
            let year = w.finance.college[p].budget.year;
            college::open_year(&mut w, p, year);
            let (_, support, total) = read(&w, p);
            let fees = w.finance.college[p].budget.l[STUDENT_FEES] as f64;
            let idx = college_index(year);
            rows.push((total / idx, (support + fees) / idx));
        }
        rows.sort_by(|a, b| a.0.same_cmp(&b.0));
        let n = rows.len();
        let (p25, p75) = (rows[n / 4].0, rows[3 * n / 4].0);
        // Before lane L2 the Group of 5's p75 was 1.08 times its p25 and the
        // FCS's 1.04 (seed 571); the NCAA's nonautonomy schools' 1.71.
        assert!(p75 > wide * p25, "tier {t}: p25 {p25:.0}, p75 {p75:.0}");
        // The university and student fees give the upper half by budget
        // more than the lower half, as real ones do (before, the support
        // filled the poorer departments' gap, so the reverse).
        let half = |r: &[(f64, f64)]| {
            let mut v: Vec<f64> = r.iter().map(|x| x.1).collect();
            v.sort_by(f64::same_cmp);
            v[v.len() / 2]
        };
        let (low, high) = (half(&rows[..n / 2]), half(&rows[n / 2..]));
        assert!(high > low, "tier {t}: given to the lower half {low:.0}, the upper {high:.0}");
    }
}

#[test]
fn a_department_that_earns_more_spends_more() {
    let mut w = world();
    let (mut moved, mut covered) = (0, 0);
    for p in tier(&w, 1) {
        let year = w.finance.college[p].budget.year;
        college::open_year(&mut w, p, year);
        let (income0, support0, total0) = read(&w, p);
        // Basketball and the other sports bring in more (and the NCAA's
        // units with them).
        let hoops = w.finance.college[p].hoops;
        w.finance.college[p].hoops = (hoops + 0.3).min(1.0);
        college::open_year(&mut w, p, year);
        let (income1, support1, total1) = read(&w, p);
        w.finance.college[p].hoops = hoops;
        college::open_year(&mut w, p, year);
        let more = income1 - income0;
        if more < 1.0e5 {
            continue;
        }
        if support1 < support0 - 1.0 {
            // Its university only covers its gap to the floor, which shrinks.
            covered += 1;
            continue;
        }
        moved += 1;
        // A department past its floor keeps 4% of the excess back.
        let spent = total1 - total0;
        assert!(spent > 0.9 * more, "program {p}: earns {more:.0} more and spends {spent:.0} more");
    }
    // Before lane L2 the support filled each department's gap, so it fell as
    // the department earned more and the budget stayed put.
    assert!(moved > 3 * covered, "spends what it earns: {moved}; covered to the floor: {covered}");
}

/// Each real university's own figure decides who gives the most, and a
/// scholarship costs what a year at that school costs.
#[test]
fn the_real_schools_costs_and_support_are_on_their_books() {
    let mut w = world();
    let mut unknown = 0;
    let known = crate::world::data::COLLEGES.iter().filter(|c| matches!(c.division, Division::FBS | Division::FCS));
    for c in known {
        let s = schools::of(&c.name).unwrap_or_else(|| panic!("{} has a row", c.name));
        unknown += usize::from(s.spent.is_none());
    }
    assert!(unknown <= 10, "{unknown} schools with no real spending");
    let at = |w: &World, name: &str| w.programs.iter().position(|p| p.real_name == name).unwrap();
    let mut line = |name: &str, k: usize| {
        let p = at(&w, name);
        let year = w.finance.college[p].budget.year;
        college::open_year(&mut w, p, year);
        w.finance.college[p].budget.l[k] as f64
    };
    // Real: UConn's and James Madison's universities and students carry far
    // more of their departments than Akron's, and Louisiana-Monroe's the
    // least.
    let mut given = |name: &str| line(name, SUPPORT) + line(name, STUDENT_FEES);
    let (uconn, madison) = (given("UConn"), given("James Madison"));
    let (akron, monroe) = (given("Akron"), given("ULM"));
    assert!(uconn > madison && madison > akron && akron > monroe, "{uconn} {madison} {akron} {monroe}");
    // Rice's private price against Texas State's in-state one; Hawaii's
    // flights against Akron's bus.
    assert!(line("Rice", SCHOLARSHIPS) > 1.8 * line("Texas State", SCHOLARSHIPS));
    assert!(line("Hawaii", TRAVEL) > 2.0 * line("Akron", TRAVEL));
}
