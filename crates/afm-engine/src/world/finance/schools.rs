//! What is known of each real Division I department's money
//! (`data/real-world/college_athletics.csv`): what a year at the school
//! costs a student, and what its university gives athletics. The README
//! beside the file names the sources.

use std::collections::HashMap;
use std::sync::LazyLock;

const CSV: &str = include_str!("../../../../../data/real-world/college_athletics.csv");

/// A real school's row.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct School {
    /// What the department spends a year, 2024 dollars.
    pub spent: Option<f64>,
    /// Tuition, room and board for a student from the state and from out of
    /// it, 2018-19 dollars (the same at a private school). None at a service
    /// academy, where nobody pays.
    pub cost: Option<(f64, f64)>,
    /// What its university gives athletics a year, its students' fees
    /// counted, 2024 dollars (Group of 5 and FCS schools).
    pub given: Option<f64>,
}

static SCHOOLS: LazyLock<HashMap<&'static str, School>> = LazyLock::new(|| {
    CSV.lines()
        .skip(1)
        .map(|line| {
            let f: Vec<&str> = line.split(',').collect();
            let n = |k: usize| f[k].parse::<f64>().ok();
            (f[0], School { spent: n(2), cost: n(4).zip(n(5)), given: n(6) })
        })
        .collect()
});

/// A school's row by its real name; none below Division I.
pub fn of(real_name: &str) -> Option<&'static School> {
    SCHOOLS.get(real_name)
}
