//! A talk that ends a meeting (thread "Let talking end meetings cleanly",
//! 2026-11-15; Cain: "I don't got a way to cleanly end the convo. All I
//! got is 'skip it'"). Before this, a goodbye ended the talk but left a
//! built staff or boss meeting, or one of the older meetings, open on its
//! own picks, so the only way out was a pick or "Skip it" (and a skipped
//! boss meeting costs his trust).
//!
//! Now, as in a real office, saying goodbye ends the meeting:
//!
//! - nothing is charged for leaving: you were there and you talked;
//! - what you didn't argue stands as it was set (the boss's goals, the
//!   plan, the staff's own routine: the recruiting coordinator still calls
//!   the commits, the position coaches still talk to the flight risks, the
//!   trainers run their plan; `settle`);
//! - what you said already counted, line by line, as it always has;
//! - a real decision with a screen of its own that the talk didn't settle
//!   (keep or let go a holdover, a firing, the rituals) leaves with you;
//!   one with no screen of its own (a second opinion, a signee's release,
//!   a star's ask, a booster's pass) closes with the meeting, the talk your
//!   answer (`answered`; Cain 2026-12-16). End always closes the talk
//!   (talk replies item 12, Cain 2026-11-19: "When i confirm 'end' on a
//!   talk it should close the convo entirely"). The decision moves to its
//!   own screen (a holdover or a firing to your staff) with a line in your
//!   inbox, but only while the world still waits on it (`waits`): a coach
//!   no longer on your staff is no call of yours. A ruling on a broken rule
//!   or an arrest is still yours too: you see him again tomorrow
//!   (`rules::again`). Until item 12 the meeting stayed open on its picks
//!   with the talk over;
//! - a decision you make in the talk is the meeting's own (thread "Fix
//!   'still your call' staff reminders", 2026-12-10, Cain: "why does this
//!   show up while i made no promise to rehire them"): letting a coach go
//!   in his firing meeting or a holdover's, a second opinion or clearing
//!   him in the trainer's meeting, a punishment in a discipline meeting.
//!   Once you confirm it, the meeting lands it as its own answer and closes
//!   (`own_answer`, `decide`). Before this the card ran the move beside the
//!   meeting, so the meeting still held its picks, and ending the talk
//!   filed "Letting him go is still your call: he stays on your staff" for
//!   a coach already gone;
//! - an interview holds no decision: its picks are questions, and a hire is
//!   an offer of its own. It ends as an interview, with him among your
//!   staff screen's candidates while his patience runs
//!   (`hiring::left_waiting`), never a line that you still owe him a hire.
//!   Nor does a coordinator's case or a coach's proposal: the week's plan
//!   and the depth chart stay as they were, and they are yours to change.
//!
//! - so does an answer to what your staff brought you, said in your own
//!   words ("yes, rest him"): the ear's card lists the answers the meeting
//!   waits on (`your_call`);
//! - a broken rule or a case still waits on you when you end its talk
//!   without an answer: you see them again tomorrow, once, and leave that
//!   one unanswered too and it goes as it does when you never hold it
//!   (`yours::put_off`; 2026-12-31: before this the meeting closed and the
//!   report, the interview or the path was never answered at all). Your
//!   boss's goals for the class stand as he set them (`settle`).
//!
//! Which meetings hold a decision, which move is each meeting's own answer
//! and the follow-up meeting on a ruling are Claude's calls, proposed, not
//! confirmed.

use super::your_call;
use crate::world::World;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::ear::Confirm;
use crate::world::folk::persona::terms::{Decision, Request};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::{arrests, hiring, owner_press, rules, staffing};
use crate::world::ground::campaign::talk as campaign;
use crate::world::infractions::yours;

/// The meetings that hold a decision of yours: when the talk ends without
/// settling it, the decision is still yours (`waits`). An interview, a
/// coordinator's case and a coach's proposal hold none: the interview's
/// picks are questions, and the week's plan and the depth chart stay as
/// they were. Proposed, not confirmed.
pub fn decides(s: &Scene) -> bool {
    matches!(
        s.kind,
        Kind::Holdover
            | Kind::Firing
            | Kind::SecondOpinion
            | Kind::StarPower
            | Kind::SigneeRelease
            | Kind::Discipline
            | Kind::Ritual
    ) || (s.kind == Kind::Booster && crate::world::folk::backers::is_pass_test(s))
}

/// Whether a scene is one of the meetings that used to stay open on its
/// own picks after the talk (lane N5c's built meetings, the older meetings).
pub fn kept_open(kind: Kind) -> bool {
    (super::super::office::plays(kind) && !super::super::office::talk_only(kind))
        || super::super::meetings::keeps_open(kind)
}

/// The talk ended a meeting: it closes, with no cost for leaving, and the
/// staff's routine runs as it would have. A decision it holds that the
/// world still waits on moves to its own screen with a line in your inbox
/// (`waits`); a ruling still to make waits for a meeting tomorrow
/// (`rules::again`); an interview ends as one (`interview_over`). Returns
/// false for a scene this doesn't cover.
pub fn close(w: &mut World, id: u32) -> bool {
    let Some(s) = w.folk.scenes.iter().find(|s| s.id == id) else { return false };
    if s.done || !kept_open(s.kind) {
        return false;
    }
    if s.kind == Kind::Interview {
        interview_over(w, id);
        return true;
    }
    if s.kind == Kind::Discipline && !s.picks.is_empty() && rules::unruled(w, s) {
        let s = s.clone();
        let name = across_name(w, &s).map(|n| crate::world::folk::plain(&n));
        scene::leave(w, id, |_, s| {
            let with = name.as_ref().map_or(String::new(), |n| format!(" with {n}"));
            s.outcome.insert(
                0,
                format!("You ended the talk{with} without a ruling. It's still yours: you'll see him again tomorrow."),
            );
        });
        rules::again(w, &s);
        super::store::close(w, id);
        return true;
    }
    if s.kind == Kind::Compliance && !s.picks.is_empty() {
        let s = s.clone();
        let who = across_name(w, &s).map_or_else(|| "them".to_string(), |n| crate::world::folk::plain(&n));
        let again = yours::put_off(w, &s);
        scene::leave(w, id, |w, s| {
            if again {
                s.outcome.insert(0, format!("{PUT_OFF} You'll see {who} again tomorrow."));
            } else {
                yours::hand(w, s);
                s.handed = None;
                s.outcome.insert(0, "You ended the talk without an answer.".into());
            }
        });
        super::store::close(w, id);
        return true;
    }
    if owner_press::ours(s) && !s.picks.is_empty() {
        let s = s.clone();
        let again = owner_press::put_off(w, &s);
        scene::leave(w, id, |w, s| {
            if again {
                s.outcome.insert(0, format!("{PUT_OFF} The owner asks again tomorrow."));
            } else {
                crate::world::folk::boss::hand(w, s);
                s.handed = None;
            }
        });
        super::store::close(w, id);
        return true;
    }
    if let Some((what, whr)) = waits(w, s) {
        let name = across_name(w, s).map(|n| crate::world::folk::plain(&n));
        let about = scene::subject_coach(w, s);
        let player = scene::subject_player(s);
        scene::leave(w, id, |w, s| {
            settle(w, s);
            s.outcome.insert(
                0,
                match &name {
                    Some(n) => format!("You ended the talk with {n}. {what} is still your call: {whr}."),
                    None => format!("You ended the talk. {what} is still your call: {whr}."),
                },
            );
        });
        super::store::close(w, id);
        let text = match &name {
            Some(n) => format!("Still your call after your talk with {n}: {}, {whr}.", crate::text::lower_first(what)),
            None => format!("Still your call: {}, {whr}.", crate::text::lower_first(what)),
        };
        let today = w.today;
        let rule = crate::world::folk::CALL_RULE;
        let small = crate::calendar::Loudness::Small;
        crate::world::folk::post_mine_about(w, today, small, true, rule, &text, about, player);
        return true;
    }
    scene::leave(w, id, |w, s| {
        let name = across_name(w, s);
        let stands = answered(s).unwrap_or("What you didn't argue stands as it was.");
        settle(w, s);
        s.outcome.insert(
            0,
            match name {
                Some(n) => format!("You wrapped it up with {n}. {stands}"),
                None => format!("You wrapped it up. {stands}"),
            },
        );
    });
    super::store::close(w, id);
    true
}

/// What ending a broken rule's or a case's talk comes to the first time.
const PUT_OFF: &str = "You ended the talk without an answer. It's still yours.";

/// What ending the talk now does, where it is more than a goodbye: a
/// broken rule or a case that still waits on your answer, or your owner. The page says it
/// before you end it.
pub fn leaves(s: &Scene) -> Option<String> {
    if s.done || s.picks.is_empty() {
        return None;
    }
    // Your owner waits a day for his answer, and then takes it as a no.
    if owner_press::ours(s) {
        return Some(if owner_press::can_wait(s) {
            "You haven't answered yet. End it and the owner asks again tomorrow.".into()
        } else {
            "You haven't answered yet, and it won't wait again. End it and the owner takes it as a no.".into()
        });
    }
    if s.kind != Kind::Compliance {
        return None;
    }
    Some(if yours::can_wait(s) {
        "You haven't answered yet. End it and you see them again tomorrow.".into()
    } else if s.step > 0 {
        "You haven't answered the last question. End it and it goes on without your word.".into()
    } else {
        format!("You haven't answered yet, and it won't wait again. End it and: {}", yours::hand_words(s.b)[1])
    })
}

/// A talk is beginning (its first opening, a first answer, a call that
/// rings already open): every other talk under way with someone in its room
/// wraps up first (`up`), as a real conversation ends when you go into
/// another with the same man (Cain 2026-12-10: "if i start a second convo
/// with the same person, the first should be wrapped up"). A talk under way
/// is one you went into and haven't ended; one set for later hasn't begun
/// and stays. A room of people is no one man's talk (`channels::parties`).
/// Returns the talks it wrapped up.
pub fn for_new(w: &mut World, new: &Scene) -> Vec<u32> {
    let them = super::channels::parties(w, new);
    if them.is_empty() {
        return Vec::new();
    }
    let under_way: Vec<u32> = w
        .folk
        .scenes
        .iter()
        .filter(|s| s.id != new.id && s.opened && !s.done)
        .filter(|s| super::channels::parties(w, s).iter().any(|x| them.contains(x)))
        .map(|s| s.id)
        .collect();
    for &id in &under_way {
        up(w, id);
    }
    under_way
}

/// Wraps up a talk under way the way a goodbye ends it (`talk::end`), with
/// what it came to kept: a meeting as `close` ends it (a decision it holds
/// moves to its own screen); a one-on-one or a check-in lands his mood and
/// the points made, or, with nothing said yet, he goes back to his day; a
/// recruit's talk ends as its own rule ends one another talk with him
/// ended (`pitch::left`: your case stands as you left it); a caller's ends
/// as its goodbye does; a draft talk files itself.
pub fn up(w: &mut World, id: u32) {
    let Some(s) = w.folk.scenes.iter().find(|s| s.id == id) else { return };
    if s.done {
        return;
    }
    if kept_open(s.kind) {
        close(w, id);
    } else {
        let name = super::channels::room_of(w, s)
            .and_then(|r| super::across(&r))
            .map(|him| crate::world::folk::plain(&super::channels::name(w, him)));
        let personal = super::store::open(w, id).is_some_and(|o| o.personal);
        scene::leave(w, id, |w, s| {
            // A recruit's talk has its own end for this: what you said
            // stands and nobody adds to it, in its own words.
            if super::recruit::is_recruit(s.kind) {
                return crate::world::folk::pitch::left(w, s);
            }
            let spoke = s.lines.iter().any(|l| l.by == 1);
            if s.kind == Kind::OneOnOne {
                let pid = s.a as u32;
                if !spoke {
                    s.outcome.push("You moved on before you got to talk.".into());
                    return;
                }
                // Something personal landed: one more week of contact, as
                // on a goodbye (personal talk, item 8).
                if personal {
                    crate::world::folk::bonds::personal(w, pid);
                }
                crate::world::folk::talks::finish_talk(w, s, pid);
            } else if super::hs_call::is_call(s.kind) {
                super::hs_call::end(w, s);
            } else {
                super::super::draft::end(w, s);
            }
            s.outcome.insert(
                0,
                match &name {
                    Some(n) => format!("You wrapped it up with {n}."),
                    None => "You wrapped it up.".into(),
                },
            );
        });
        super::store::close(w, id);
    }
    // A check-in ends with its stop's list.
    w.folk.checks.open.retain(|o| o.scene != id);
}

/// The decision a meeting leaves open when you end the talk, and the
/// screen it moves to: only a decision with a screen of its own can still
/// be yours once the meeting closes. Proposed, not confirmed.
fn still_yours(kind: Kind) -> Option<(&'static str, &'static str)> {
    match kind {
        Kind::Holdover => Some(("Keeping him", "he stays on your staff until you let him go from the staff screen")),
        Kind::Firing => Some(("Letting him go", "he stays on your staff until you let him go from the staff screen")),
        Kind::Ritual => Some(("The rituals", "they stay as they were until you set them from your team rules")),
        _ => None,
    }
}

/// What a meeting whose decision has no screen of its own comes to when you
/// end its talk without a pick: the talk was your answer (thread "Clear
/// stale after-talk markers", 2026-12-16, Cain: "sometimes meetings show
/// this despite me properly ending the convo"). Before this, a signee's
/// ask to be let out, a star's ask, a second opinion and a booster's pass
/// filed "Still your call ...: the decision, it stands as it was until you
/// take it up again" in your inbox, red, while the meeting closed, so
/// there was nowhere to take it up and the line waited on you for good.
/// None for a meeting that holds no such decision. Proposed, not confirmed.
fn answered(s: &Scene) -> Option<&'static str> {
    if !decides(s) || s.picks.is_empty() || still_yours(s.kind).is_some() {
        return None;
    }
    Some(match s.kind {
        Kind::SigneeRelease => {
            "You didn't let him out, so he stays signed with you: what you told him and his family is your answer."
        }
        Kind::SecondOpinion => "No second opinion: his care stays with your trainers' plan.",
        Kind::Discipline => return None,
        _ => "What you told him is your answer.",
    })
}

/// The man across, by name, for the outcome line.
fn across_name(w: &World, s: &Scene) -> Option<String> {
    let room = super::store::room(w, s.id).or_else(|| super::super::office::room(w, s))?;
    let him = super::across(&room)?;
    Some(super::channels::name(w, him))
}

/// What still happens when you leave without settling it: the staff's own
/// routine, the committee's verdict. Never a cost for leaving.
fn settle(w: &mut World, s: &mut Scene) {
    match s.kind {
        Kind::Recruiting | Kind::FlightRisks | Kind::Trainer => crate::world::folk::takeover::settle(w, s),
        Kind::JobInterview => crate::world::folk::dialogue::settle(w, s),
        Kind::BossMeeting if s.c == campaign::CODE => campaign::settle(w, s),
        _ => {}
    }
}

/// The decision a meeting still holds for you as the talk ends, and where
/// it waits, or None when nothing waits on you: a meeting that holds none,
/// one the talk settled (its picks are gone), or a coach no longer on your
/// staff (let go in this talk, another or from the staff screen). Only a
/// decision the world still waits on leaves a line in your inbox.
/// Proposed, not confirmed.
fn waits(w: &World, s: &Scene) -> Option<(&'static str, &'static str)> {
    if !decides(s) || s.picks.is_empty() {
        return None;
    }
    let yours = |c: u64| {
        let c = c as usize;
        c < w.coaches.len() && super::super::office::asks::yours(w, c)
    };
    match s.kind {
        // The whole holdover staff in one room.
        Kind::Holdover if s.a == u64::MAX => {
            Some(("Keeping them", "they stay on your staff until you let them go from the staff screen"))
        }
        Kind::Firing | Kind::Holdover if !yours(s.a) => None,
        // A ruling still to make waits for a meeting of its own
        // (`rules::again`); one made needs nothing.
        Kind::Discipline => None,
        // A decision with no screen of its own closes with the meeting:
        // the talk was your answer (`answered`).
        kind => still_yours(kind),
    }
}

/// An interview the talk ended: it held no decision of yours (its picks
/// are questions; a hire is an offer of its own), so it ends as an
/// interview. The talk may have hired him; else he is among your staff
/// screen's candidates and his patience runs from today
/// (`hiring::left_waiting`), with no line that you still owe him a hire
/// (Cain 2026-12-10: "i didn't promise to hire them").
fn interview_over(w: &mut World, id: u32) {
    let Some(s) = w.folk.scenes.iter().find(|s| s.id == id) else { return };
    let (c, role) = (s.a as usize, staffing::role_from(s.b));
    let Some(name) = w.coaches.get(c).map(|co| crate::world::folk::plain(&co.name)) else { return };
    let hired = super::super::office::asks::yours(w, c);
    if !hired {
        hiring::left_waiting(w, c, role);
    }
    scene::leave(w, id, |_, s| {
        s.outcome.insert(
            0,
            if hired {
                format!("You interviewed {name}. He's on your staff now.")
            } else {
                format!("You interviewed {name}. He's among your staff screen's candidates if you want to make him an offer.")
            },
        );
    });
    super::store::close(w, id);
}

/// The action that takes a man back from his suspension (the talks'
/// `reinstate`).
pub const BACK: &str = "reinstate";
/// The ear's action that moves a man on your depth chart.
pub const DEPTH: &str = "depth";

/// The ear's action that pulls a recruit's offer.
pub const PULL: &str = "pull_offer";

/// The meeting's own answer that a move you confirm in its talk is: letting
/// the coach across go in his firing meeting or a holdover's, a second
/// opinion or clearing him in the trainer's meeting about his injury, a
/// punishment in a discipline meeting (sitting him a game for "suspended",
/// the start for "benched", dismissal or release for "cut"; telling him he's
/// back lets him play on his arrest's or his court day's), a signee's offer
/// pulled (he goes) or his visit (he comes before he decides). Only a pick the
/// meeting still offers, and only on the man the meeting is about. None
/// leaves the move to run as it always has. Proposed, not confirmed.
pub fn own_answer(s: &Scene, him: Them, c: &Confirm) -> Option<u32> {
    // One of the meeting's own answers, given in your words (`your_call`).
    if let Confirm::Action(a) = c
        && a.key == your_call::CALL
    {
        let code = a.steps.first()?.1.get("code")?.as_u64()?;
        return your_call::listed(s).into_iter().map(|p| p.code).find(|&k| u64::from(k) == code);
    }
    let (coach, player) = (Them::Coach(s.a as usize), s.a as u32);
    let codes: &[u32] = match (s.kind, c) {
        (Kind::Firing, Confirm::Decision(Decision::CoachLetGo)) if him == coach => &[70],
        (Kind::Holdover, Confirm::Decision(Decision::CoachLetGo)) if him == coach && s.a != u64::MAX => &[22],
        // "Report it" as an ask of your director is your call on the lead.
        (Kind::Compliance, Confirm::Request(Request::SelfReport)) => &[601, 701],
        (Kind::SecondOpinion, Confirm::Request(r) | Confirm::RequestOf(_, r)) => match r {
            Request::SecondOpinion(id) if *id == player => &[700],
            Request::Clear(id) if *id == player => &[702],
            _ => &[],
        },
        // A signee who asks out: pulling his offer or cutting him loose is
        // letting him go.
        (Kind::SigneeRelease, Confirm::Decision(Decision::OfferPulled | Decision::Cut)) => &[70],
        (Kind::SigneeRelease, Confirm::Action(a)) if a.key == PULL && a.about == Some(player) => &[70],
        (Kind::SigneeRelease, Confirm::Request(Request::Other(x))) if x == super::recruit::VISIT => &[71],
        (Kind::Discipline, Confirm::Decision(d)) if him == Them::Player(player) => match (s.b, d) {
            (arrests::ARREST, Decision::Suspended | Decision::Benched) => &[521],
            (arrests::ARREST, Decision::Cut) => &[524],
            (arrests::ARREST, Decision::Starting) => &[523],
            (arrests::COURT, Decision::Starting) => &[530, 534, 533, 537],
            (arrests::COURT, Decision::Cut) => &[536],
            (arrests::COURT, Decision::Suspended | Decision::Benched) => &[535, 531],
            (b, Decision::Suspended) if b < arrests::ARREST => &[503],
            (b, Decision::Benched) if b < arrests::ARREST => &[506],
            (b, Decision::Cut) if b < arrests::ARREST => &[505],
            _ => &[],
        },
        // A scholarship said to the one family on your campus is the offer on
        // the spot; with more of them there, whose son it is for is on the
        // answer you give.
        (Kind::Ground, Confirm::Offer(_)) => {
            let mut on = s.picks.iter().filter(|p| your_call::on_the_spot(s, p));
            return on.next().map(|p| p.code).filter(|_| on.next().is_none());
        }
        // A coach argued for a young starter and you put him ahead of the
        // man he'd replace: that is your yes to his proposal.
        (Kind::Proposal, Confirm::Action(a)) if a.key == DEPTH && matches!(s.c, 1 | 5) => {
            let (young, vet) = (s.b >> 32, s.b & 0xFFFF_FFFF);
            let ids = a.steps.iter().find_map(|x| x.1.get("ids")?.as_array());
            let at = |id: u64| ids.and_then(|v| v.iter().position(|x| x.as_u64() == Some(id)));
            match (at(young), at(vet)) {
                (Some(y), Some(v)) if y < v => &[75],
                _ => &[],
            }
        }
        (Kind::Discipline, Confirm::Action(a)) if a.key == BACK && a.about == Some(player) => match s.b {
            arrests::ARREST => &[523],
            arrests::COURT => &[530, 534, 533, 537],
            _ => &[],
        },
        _ => &[],
    };
    codes.iter().copied().find(|&k| s.picks.iter().any(|p| p.code == k))
}

/// Lands a move you confirmed in a meeting's talk as the meeting's own
/// answer (`own_answer`): the meeting runs it as if you had picked it, and
/// what it comes to stands as its outcome. What the pick would have had
/// you and him say is left out, since the talk said it in your words and
/// his. What a meeting that goes on asks you next stays, and so does a
/// ruling on your job. A meeting it closes closes its talk.
pub fn decide(w: &mut World, id: u32, code: u32) -> Result<(), String> {
    let was = w.folk.scenes.iter().find(|s| s.id == id).ok_or("No such meeting.")?;
    let (before, at, on) = (was.lines.len(), was.a, was.picks.iter().map(|p| p.code).collect::<Vec<_>>());
    let s = scene::answer(w, id, code)?;
    // The boss's goals come one by one on the same answers (`Scene.a`).
    let next = !s.done && (s.a != at || s.picks.iter().any(|p| !on.contains(&p.code)));
    let theirs = next || s.kind == Kind::Compliance;
    if let Some(k) = w.folk.scenes.iter().position(|x| x.id == id) {
        let mut n = 0;
        w.folk.scenes[k].lines.retain(|l| {
            n += 1;
            n <= before || l.by == 0 || (theirs && l.by != 1)
        });
    }
    if s.done {
        super::store::close(w, id);
    }
    Ok(())
}
