//! Big for you's letters (`world::yours`): every piece of news told at
//! `Weight::Letter` or up comes once as a letter, on its sender's
//! letterhead, stamped when it was told. The news names the sender, the
//! subject and the body; with none the line is the subject and its note
//! the body, on your chief of staff's memo.

use afm_engine::world::World;
use afm_engine::world::folk::Team;
use afm_engine::world::yours::{self, Desk, From, Group, News};

use super::super::people::Job;
use super::{INJURIES, JOB, Mail, PLAYERS, PORTAL, Pen, RECRUITING, STAFF, fnv};
use crate::views::TeamRef;

/// The letter's id: one a piece of news, whatever its words.
pub fn id_of(n: &News) -> u64 {
    fnv(&format!("yours|{}", n.key))
}

fn job(d: Desk) -> Job {
    match d {
        Desk::Trainer => Job::Trainer,
        Desk::Compliance => Job::Compliance,
        Desk::Personnel => Job::Personnel,
        Desk::Academics => Job::Academics,
        Desk::Communications => Job::Communications,
    }
}

/// The letters for the news told by now that have none yet. News of another
/// team (one you have left, or one that hired someone else) is written on
/// that team's letterhead.
pub(super) fn letters(pen: &mut Pen, filed: &dyn Fn(u64) -> bool) {
    let here = pen.me;
    write(pen, filed, &|n| n.team.is_none_or(|t| team_ref(t) == here));
    pen.out.extend(elsewhere(pen.w, Some(here), filed));
}

/// The letters from a team that isn't yours (`here`), on its own letterhead:
/// the school or club that let you go, or that filled the job you wanted.
/// Out of work they are the only ones written.
pub(super) fn elsewhere(w: &World, here: Option<TeamRef>, filed: &dyn Fn(u64) -> bool) -> Vec<Mail> {
    let mut out = Vec::new();
    for n in yours::letters(w) {
        let Some(team) = n.team.filter(|&t| Some(team_ref(t)) != here && !filed(id_of(n))) else { continue };
        let (dear, to, _) = super::your_names(w);
        let mut pen = Pen { w, me: team_ref(team), dear, to, out: Vec::new() };
        write(&mut pen, filed, &|x| x.key == n.key);
        out.append(&mut pen.out);
    }
    out
}

fn team_ref(t: Team) -> TeamRef {
    match t {
        Team::College(i) => TeamRef::College(i),
        Team::Nfl(i) => TeamRef::Nfl(i),
        Team::High(i) => TeamRef::HighSchool(i),
        Team::Other(i) => TeamRef::Other(i),
    }
}

fn write(pen: &mut Pen, filed: &dyn Fn(u64) -> bool, which: &dyn Fn(&News) -> bool) {
    let w: &World = pen.w;
    for n in yours::letters(w).into_iter().filter(|n| which(n)) {
        let id = id_of(n);
        if filed(id) {
            continue;
        }
        let at = w.local(n.at);
        let l = n.letter.clone().unwrap_or_default();
        let subject = if l.subject.is_empty() { afm_engine::world::folk::plain(&n.text) } else { l.subject };
        let tag = format!("yours|{}", n.key);
        let mut m = match l.from {
            From::Boss => pen.boss_letter(&tag, at.date, at.minute, subject),
            From::Head => pen.head_letter(&tag, at.date, at.minute, subject),
            From::League => pen.notice(&tag, at.date, subject),
            From::Office(d) => pen.memo(&tag, at.date, at.minute, job(d), subject),
            From::Staff => pen.memo(&tag, at.date, at.minute, Job::ChiefOfStaff, subject),
        };
        (m.id, m.date, m.minute) = (id, at.date, at.minute);
        m.body = if l.body.is_empty() {
            let mut b = vec![format!("{},", pen.dear), n.text.clone()];
            if !n.note.is_empty() {
                b.push(n.note.clone());
            }
            b
        } else {
            std::iter::once(format!("{},", pen.dear)).chain(l.body).collect()
        };
        m.about = n.about;
        m.ids = super::ids_in(&m.body.join(" "));
        m.keys |= match n.group {
            Group::Results => PLAYERS,
            Group::Hurt => INJURIES | PLAYERS,
            Group::Lost | Group::Gained => PLAYERS | PORTAL,
            Group::Job => JOB,
            Group::Staff => STAFF,
            Group::Missed => RECRUITING | PLAYERS,
        };
        m.loud = if n.weight == yours::Weight::Stop { 3 } else { 2 };
        pen.out.push(m);
    }
}
