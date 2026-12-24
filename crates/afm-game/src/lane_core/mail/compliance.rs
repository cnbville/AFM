//! Rule trouble as letters (the inbox lane, row 62 of the event table): the
//! compliance office's notice when your own practice week was found out,
//! read from the one store of infractions (`world::infractions`, your
//! practice cases). Every other step of a case, its ruling too, is told by
//! the engine (`infractions::heard`) and written by `mail::yours`.

use afm_engine::calendar::{Date, Moment};

use super::Pen;

/// A notice for each practice case dated in `from..=to`: how it came out
/// and what it cost, on the day it was ruled. Filed at 1 PM Eastern, since the desk keeps the date
/// only.
pub(super) fn practice_cases(pen: &mut Pen, from: Date, to: Date) {
    let w = pen.w;
    let cases: Vec<_> = afm_engine::world::infractions::your_practice_cases(w).collect();
    for (k, c) in cases.iter().enumerate().rev() {
        // A state association rules weeks after it opens one; the others are
        // ruled the day they came out.
        let Some(date) = c.decided.or(c.opened).filter(|_| c.ruled) else { continue };
        if !(from..=to).contains(&date) {
            continue;
        }
        let what: &[String] = c.acts.first().map_or(&[], |&a| &w.infractions.acts[a as usize].what);
        let short = what.first().map_or("", |s| s.trim_end_matches('.'));
        let subject =
            if short.is_empty() { "Practice rules: found out".to_string() } else { format!("Practice rules: {short}") };
        let mut m = pen.notice(&format!("practicecase|{k}"), date, subject);
        m.minute = w.local(Moment::at(date, 13, 0)).minute;
        m.body = vec![format!("{},", pen.dear), format!("We were found out: {}.", c.how.trim_end_matches('.'))];
        m.body.extend(what.iter().map(|x| format!("{}.", x.trim_end_matches('.'))));
        m.body.push(format!("The ruling: {}.", c.ruling.trim_end_matches('.')));
        m.loud = 3;
        m.count = 1;
        pen.out.push(m);
    }
}
