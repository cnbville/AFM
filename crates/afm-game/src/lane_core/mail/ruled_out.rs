//! The letter on the day a player of yours is ruled out for something other
//! than an injury (screen gaps 12-22, gap 7): academically ineligible,
//! suspended, sitting a transfer year or opted out. It reads the game's own
//! answer (`availability::out`), names each man once (`Desk::ruled_out`)
//! and is one plain mail, so it can move onto the big-news letters as it is.
//! Injuries have the trainers' memo (`trainer`); a man in the portal or cut
//! has his own news.

use afm_engine::world::World;
use afm_engine::world::availability::{self, Bar};
use afm_engine::world::desk::Mail;

use super::super::links;
use super::super::people::Job;
use super::{PLAYERS, Pen, your_names};
use crate::views::{self, TeamRef};

/// The bars this letter tells.
fn told(b: Bar) -> bool {
    matches!(b, Bar::Grades | Bar::Suspended | Bar::Transfer | Bar::OptedOut)
}

/// Your players out today for a bar this letter tells, with why.
pub(super) fn out_now(w: &World, me: TeamRef) -> Vec<(usize, availability::Out)> {
    views::roster_people(w, me)
        .into_iter()
        .filter_map(|k| availability::out(w, k).filter(|o| told(o.bar)).map(|o| (k, o)))
        .collect()
}

/// Today's letter for the men newly ruled out (not in `already`), if any.
pub(super) fn letter(w: &World, me: TeamRef, now: &[(usize, availability::Out)], already: &[u32]) -> Option<Mail> {
    let fresh: Vec<&(usize, availability::Out)> =
        now.iter().filter(|(k, _)| !already.contains(&w.people[*k].player.id)).collect();
    if fresh.is_empty() {
        return None;
    }
    let (dear, to, _) = your_names(w);
    let pen = Pen { w, me, dear, to, out: Vec::new() };
    let job = match me {
        TeamRef::College(_) => Job::Compliance,
        TeamRef::HighSchool(_) => Job::Principal,
        _ => Job::Operations,
    };
    let d = w.today;
    let n = fresh.len();
    let subject = match fresh.as_slice() {
        [(k, o)] => format!("{} is ruled out: {}", w.people[*k].name, o.why),
        _ => format!("{n} players ruled out"),
    };
    let ids: Vec<u32> = fresh.iter().map(|(k, _)| w.people[*k].player.id).collect();
    let tag = format!("ruledout|{}", ids.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","));
    let mut m = pen.memo(&tag, d, pen.stamp(d, 17 * 60), job, subject);
    m.body = vec![format!(
        "{}, {} can't play until this clears:",
        pen.dear,
        if n == 1 { "one of our players" } else { "these players" }
    )];
    m.table = vec![vec!["Player".into(), "Pos".into(), "Role".into(), "Why".into()]];
    let mut starter = false;
    for (k, o) in &fresh {
        let p = &w.people[*k];
        starter |= p.last_role == Some(afm_engine::player::PlayingTime::Starter);
        m.table.push(vec![
            links::player(p.player.id, &p.name),
            p.player.position.name().into(),
            afm_engine::world::eligibility::label_role(w, p).map_or("", views::role_words).into(),
            afm_engine::text::upper_first(&o.why),
        ]);
    }
    m.body.push(format!(
        "The game sits them, and so does the staff's {}: the next man who can go starts in their place.",
        links::screen("depth", "depth chart")
    ));
    if now.len() > n {
        m.body.push(format!("With them, {} of our players can't play right now.", now.len()));
    }
    m.count = n as u32;
    m.ids = ids;
    m.keys = PLAYERS;
    m.loud = if starter { 2 } else { 1 };
    Some(m)
}
