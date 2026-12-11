//! Your Group of 6 title game as a choice (2027 on, Cain 2026-12-10: "Let
//! them keep it, with a option to opt out for teams that are in play-off
//! contention"): the Monday after the league sets its title game, if your
//! team is in it and the committee ranks it, your chief of staff writes with
//! the staff's read, and you play for the title or turn the place down, the
//! next team in the standings playing instead. Left unanswered, you play.

use afm_engine::calendar::Date;
use afm_engine::world::desk::act::ACK;

use super::super::people::Job;
use super::{ABOUT_TEAM, JOB, Pen, act, answer, team_code};
use crate::views::TeamRef;

/// The memo of Monday `d`, when the choice is open.
pub(super) fn choice(pen: &mut Pen, d: Date) {
    let w = pen.w;
    let TeamRef::College(pi) = pen.me else { return };
    let Some(staff_out) = w.title_game_choice(pi) else { return };
    // The title games' Saturday is this week.
    let day = w.dates.conference_championships;
    if d >= day || d < day.add(-6) {
        return;
    }
    let conf = w.programs[pi].conference.clone();
    let mut m = pen.memo(&format!("title-game|{pi}"), d, 8 * 60, Job::ChiefOfStaff, format!("The {conf} title game"));
    m.body = vec![
        format!("{},", pen.dear),
        format!(
            "We are in the {conf} title game on Saturday, and the committee has us in the playoff picture. A team in contention may turn its place down; the next team in the standings would play instead."
        ),
        "Win it and the league title and its automatic bid are ours. Lose it and we drop in the ranking, maybe out of the field. Turn it down and we keep where we stand, but the title and the bid go to someone else.".into(),
        if staff_out {
            "The staff's read: our place is worth more than the game. We would sit it out.".into()
        } else {
            "The staff's read: the game is worth playing. We would take our place.".into()
        },
    ];
    m.answers = vec![
        answer("We play for the title", "You take your place in the title game.", ACK, pi as u32),
        answer(
            "Turn the place down",
            "You sit the game out: the next team in the standings plays, and you can't win the league title or its automatic bid.",
            act::DECLINE_TITLE,
            pi as u32,
        ),
    ];
    m.answer_by = Some(day.add(-1));
    m.if_not = "You play in the title game.".into();
    m.keys = JOB;
    m.loud = 2;
    m.about = Some((ABOUT_TEAM, team_code(pen.me)));
    pen.out.push(m);
}
