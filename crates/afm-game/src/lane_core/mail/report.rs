//! "Your staff, yesterday" (hands-on lane J10): one letter a morning from
//! your chief of staff, only when your staff did something in your name
//! the day before, grouped by duty. Every line says what was done, the
//! staff's own reason (its read of the man as a range, so you can judge
//! its eye) and the door to the screen where you can still act. It reads
//! the one list every staff-held duty writes (`front_office::report`); no
//! money is named here (an NIL move links to the NIL desk).

use afm_engine::calendar::Date;
use afm_engine::world::front_office::Duty;
use afm_engine::world::front_office::report::Act;

use super::super::links;
use super::super::people::Job;
use super::{MONEY, PEOPLE, PLAYERS, PORTAL, Pen, RECRUITING, STAFF};
use crate::views::TeamRef;

/// Where "Who runs what" is, by seat.
fn who_runs(me: TeamRef) -> &'static str {
    match me {
        TeamRef::College(_) => "recruit_board",
        TeamRef::HighSchool(_) => "school",
        _ => "fo_office",
    }
}

/// The topic keys a duty's lines carry.
fn keys(d: Duty) -> u16 {
    match d {
        Duty::Portal => PORTAL | PLAYERS,
        Duty::Board | Duty::Visits => RECRUITING,
        Duty::Nil => MONEY,
        Duty::Squads | Duty::InjuredReserve => PLAYERS,
        Duty::Players => PEOPLE | PLAYERS,
        Duty::Install => STAFF | PLAYERS,
        _ => MONEY | PLAYERS,
    }
}

/// One act as a table row: the duty, what was done (the man linked), why,
/// and the door.
fn row(a: &Act) -> Vec<String> {
    let mut what = match &a.who {
        Some((id, name)) => a.what.replacen(name.as_str(), &links::player(*id, name), 1),
        None => a.what.clone(),
    };
    // The man let go for it, linked too: who came and who left side by
    // side (a waiver claim at a full 53).
    if let Some((id, name)) = &a.gone {
        let link = links::player(*id, name);
        what = match what.rfind(name.as_str()) {
            Some(k) => format!("{}{link}{}", &what[..k], &what[k + name.len()..]),
            None => what,
        };
    }
    let door =
        if a.door.screen.is_empty() { String::new() } else { format!("[[s:{}|{}]]", a.door.screen, a.door.text) };
    let why = afm_engine::text::upper_first(&a.why);
    vec![a.duty.name().into(), what, why, door]
}

/// The letters for the mornings `from..=to` (your local days): the one on
/// day `d` tells what your staff did on `d - 1`.
pub(super) fn morning(pen: &mut Pen, from: Date, to: Date) {
    let w = pen.w;
    if w.front_office.report.acts.is_empty() {
        return;
    }
    for d in from.0..=to.0 {
        let d = Date(d);
        let mut acts: Vec<&Act> = w.front_office.report.on(d.add(-1)).collect();
        if acts.is_empty() {
            continue;
        }
        // The words you left to your staff (J13), in no standing duty, last.
        acts.sort_by_key(|a| Duty::ALL.iter().position(|x| *x == a.duty).unwrap_or(Duty::ALL.len()));
        let n = acts.len();
        let subject = match n {
            1 => "Your staff, yesterday: 1 move".to_string(),
            n => format!("Your staff, yesterday: {n} moves"),
        };
        let mut m = pen.memo(&format!("morning|{}", d.0), d, 7 * 60 + 30, Job::ChiefOfStaff, subject);
        m.body = vec![
            format!(
                "{}, here is what your staff did in your name yesterday, with the reason for each. The last column is the door: where you can still change it.",
                pen.dear
            ),
            format!("Every duty is yours to take back any day: [[s:{}|who runs what]] has them.", who_runs(pen.me)),
        ];
        m.table = std::iter::once(vec!["Duty".into(), "Done".into(), "Why".into(), "Your move".into()])
            .chain(acts.iter().map(|a| row(a)))
            .collect();
        m.ids = acts.iter().flat_map(|a| a.who.iter().chain(a.gone.iter()).map(|x| x.0)).collect();
        m.count = n as u32;
        m.keys = STAFF | acts.iter().fold(0, |k, a| k | keys(a.duty));
        m.loud = 1;
        pen.out.push(m);
    }
}
