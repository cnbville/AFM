//! The compliance office (section 6.13): your school's director of
//! compliance, the head of its office (infractions lane IF4,
//! `infractions::office`), answers "what's
//! allowed?" in plain words from the era's rule book: today's recruiting
//! period, NIL, revenue sharing and the roster limits (`calendar`,
//! `world/ncaa.rs`). Your athletic director knows the same rules.
//!
//! A break your director brings you, the NCAA's investigator and the case
//! play as their own meeting since lane IF6 (`infractions::yours`): the
//! investigator is a drawn person keyed by the case, named and known here.
//! A waiver and an appeal need stores the world doesn't keep yet: they are
//! weighed as requests and say so (proposed, not confirmed).

use super::super::Them;
use super::super::knows::{Known, Source, Topic};
use super::super::wants::Kind as WhoKind;
use crate::world::World;
use crate::world::folk::Team;

/// The compliance director at a college: a drawn person keyed by the
/// school. None at the other levels (the NFL's league office and a high
/// school's state association come with their own lanes).
pub fn director(_w: &World, team: Team) -> Option<Them> {
    matches!(team, Team::College(_)).then(|| Them::Drawn(WhoKind::Compliance, key(team)))
}

/// The drawn director's key.
pub fn key(team: Team) -> u64 {
    0xC0_4D11 ^ team.key() << 8
}

/// His name: the office's director the world keeps (lane IF4), or for a
/// school whose office isn't staffed yet, drawn the way the screens draw a
/// staff job (`staffing::draw_person`).
pub fn name(w: &World, who: Them) -> Option<String> {
    if let Some(n) = crate::world::infractions::yours::investigator_name(w, who) {
        return Some(n);
    }
    let Them::Drawn(WhoKind::Compliance, k) = who else { return None };
    let kept = (0..w.programs.len())
        .find(|&j| key(Team::College(j)) == k)
        .map(|j| &crate::world::infractions::office::of(w, crate::world::people::Who::Prog(j)).director)
        .filter(|d| d.rating > 0);
    Some(match kept {
        Some(d) => d.name.clone(),
        None => crate::world::folk::staffing::draw_person(w, k, "Director of compliance", 0.0, None).name,
    })
}

/// Whether the compliance director is a woman: the office's director the
/// world keeps (lane IF4), else the drawn one (a man, as `staffing` draws).
pub fn director_she(w: &World, who: Them) -> bool {
    if let Some(she) = crate::world::infractions::yours::investigator_she(w, who) {
        return she;
    }
    let Them::Drawn(WhoKind::Compliance, k) = who else { return false };
    (0..w.programs.len())
        .find(|&j| key(Team::College(j)) == k)
        .map(|j| &crate::world::infractions::office::of(w, crate::world::people::Who::Prog(j)).director)
        .is_some_and(|d| d.rating > 0 && d.she)
}

/// Whether he is the compliance director or your athletic director: the
/// people who know the rules (an NCAA investigator speaks to the case, not
/// your school's limits).
pub(super) fn knows_rules(w: &World, him: Them) -> bool {
    (matches!(him, Them::Drawn(WhoKind::Compliance, _)) && !crate::world::infractions::yours::is_investigator(him))
        || matches!(him, Them::Cast(r, _) if r.role == crate::world::folk::cast::Role::AthleticDirector
            && Some(r.team) == Team::seat(w))
}

/// The rules today, in words.
pub fn words(w: &World) -> Vec<String> {
    let Some(Team::College(p)) = Team::seat(w) else { return Vec::new() };
    let mut v = Vec::new();
    let year = w.year;
    let prog = &w.programs[p];
    v.push(if crate::calendar::has_calendar(prog.division) {
        format!("we're in {} for recruiting", w.period(p, w.today).a_name())
    } else {
        "our level has no recruiting calendar: we can meet a recruit any day".into()
    });
    v.push(if crate::world::ncaa::nil_open(prog, year) {
        "players can be paid for their name, image and likeness, through the collective and their own deals".into()
    } else if crate::world::ncaa::service_academy(prog) && crate::world::ncaa::nil_era(year) {
        "our players are service members: federal ethics rules bar them from NIL money, and the academy pays their way"
            .into()
    } else {
        "any payment to a recruit or his family is a violation, and so is a booster arranging one".into()
    });
    if crate::world::ncaa::shares_revenue(prog, w.dates.season) {
        v.push("the school shares revenue with players directly, up to the cap".into());
    }
    let (limit, signees) = crate::world::ncaa::roster_limits(prog, w.dates.season);
    // A yearly signing cap only where the NCAA sets one (realism audit item
    // 13): under the House limit the roster limit is the only bound.
    let capped = !crate::world::ncaa::whole_roster_limit(prog, w.dates.season)
        && crate::world::ncaa::scholarship_rules(prog.division, w.dates.season, true).1.is_some();
    if crate::world::ncaa::service_academy(prog) {
        v.push(
            "nobody here is on athletic aid, so no scholarship or roster limit counts our players; the squad is what we carry"
                .into(),
        );
    } else if limit > 0 && capped {
        v.push(format!("our roster limit is {limit}, and we can add {signees} new signees"));
    } else if limit > 0 {
        v.push(format!("our roster limit is {limit}"));
    }
    v
}

/// What he knows when you ask about the rules.
pub fn knows(w: &World, him: Them, topic: Topic) -> Vec<Known> {
    if topic == Topic::Case {
        return crate::world::infractions::yours::knows(w, him, topic);
    }
    if topic != Topic::Rules || !knows_rules(w, him) {
        return Vec::new();
    }
    let v = words(w);
    if v.is_empty() {
        return Vec::new();
    }
    vec![Known {
        topic,
        about: None,
        from: Source::Job,
        eye: 18.0,
        point: None,
        says: Vec::new(),
        words: v.join("; "),
        sure: 0.95,
        day: None,
    }]
}
