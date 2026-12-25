//! Your bowl as a choice: the Monday after Selection Day your chief of staff
//! writes with what a no would cost and what the staff would do, and you
//! take the game or turn it down by Tuesday, the next team asked playing
//! instead (`afm_engine::world::bowls`). Left unanswered, you play.

use afm_engine::calendar::{Date, day_text};
use afm_engine::world::bowls;
use afm_engine::world::desk::act::ACK;

use super::super::people::Job;
use super::{ABOUT_TEAM, JOB, Pen, act, answer, team_code};
use crate::views::TeamRef;

/// The memo of Monday `d`, when the choice is open.
pub(super) fn choice(pen: &mut Pen, d: Date) {
    let w = pen.w;
    let TeamRef::College(pi) = pen.me else { return };
    if d != w.dates.selection_day.add(1) {
        return;
    }
    let Some(c) = bowls::choice(w, pi) else { return };
    let opp = w.programs[c.against].name(w.options.names).to_string();
    let out = (c.out * 100.0).round() as u32;
    let mut m = pen.memo(&format!("bowl|{pi}"), d, 8 * 60, Job::ChiefOfStaff, format!("The {}: do we go?", c.bowl));
    m.body = vec![
        format!("{},", pen.dear),
        format!(
            "The {} wants our answer by tomorrow night. It is {opp} on {}. A school may say no, and the next team they ask plays instead.",
            c.bowl,
            day_text(c.day)
        ),
        format!(
            "If we stay home we lose the game, up to 15 more practices for the young players and the bowl on our record. The seniors would lose their last game together, and they would hold it against you.{}",
            if c.fined { " Our league would fine the school $500,000." } else { "" }
        ),
        if out > 0 {
            format!("{out}% of our regulars couldn't play today.")
        } else {
            "Every one of our regulars could play today.".into()
        },
        if c.staff_no {
            "The staff's read: we are too thin to put a team out there. We would stay home.".into()
        } else {
            "The staff's read: go and play.".into()
        },
    ];
    m.answers = vec![
        answer("We're going", "You take the bowl.", ACK, pi as u32),
        answer(
            "Turn it down",
            "Your season is over and the next team asked plays instead. This can't be taken back.",
            act::DECLINE_BOWL,
            pi as u32,
        ),
    ];
    m.answer_by = Some(bowls::answer_by(w));
    m.if_not = "You play the bowl.".into();
    m.keys = JOB;
    m.loud = 2;
    m.about = Some((ABOUT_TEAM, team_code(pen.me)));
    pen.out.push(m);
}
