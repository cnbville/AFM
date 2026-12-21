//! Who leads a talk, and how the power between you sets how he speaks
//! (talk direction lane TD1, items 3 and 4, agreed by Cain 2026-12-10:
//! "it's why he talks about scheme after i specifically told him i want to
//! focus on private first"; "it feels inhumane"). Before this nothing said
//! who leads a meeting: every man pushed his own goals whoever sat across
//! from him, a candidate opened your interview before you spoke, and a
//! player you called in about a rule break spoke first.
//!
//! One read beside the leverage read (`leverage::read`):
//!
//! - **Who asked for the talk** (`Asked`), by the meeting: you call a man
//!   in, call him, visit him; he comes to you, calls you, calls you in.
//! - **Who leads** (`Leads`): the man who asked leads. Close men (a player
//!   whose bond with you is "trusts you" or more, anyone else whose trust
//!   in you is `CLOSE_TRUST` or more) share the lead, except in a meeting
//!   about his job, his conduct, your goals or a rules matter (`FORMAL`).
//! - **His part** (`Lead::his_part`): the part that is his to lead whoever
//!   leads the rest. A stake he decides, alone or with you, holding the
//!   stronger hand (an agent's client with three teams calling: the money;
//!   a five-star's choice of school), and at his own home the welcome and
//!   his family.
//! - **The power between you** (`Power`): less, even or more, from what he
//!   is to you and his hand (`Hand`): a man below you (your player, your
//!   staff when you're the head coach, a recruit, a candidate) has less
//!   unless his hand is strong, your boss more unless his is weak, anyone
//!   else by his hand.
//!
//! The read only words his card (`card`) and sizes one small cost: your
//! own business pushed past the lead of a man who leads and holds more of
//! the power or is your boss (the boss in his goals meeting, a booster at
//! his table) costs
//! a little trust once a talk (`PAST_LEAD`). It decides nothing else the
//! game decides. Rooms of people are the group meetings' (GM1-GM5).
//!
//! Every size and pick here is Claude's, proposed, not confirmed (the
//! spec's "Every size", `docs/design/talk-direction.md`).

use super::super::Them;
use super::super::ear::{Act, Reading};
use super::super::makeup;
use super::super::room::{Channel, Place, Room};
use super::super::wants::Kind;
use super::leverage::{self, Decides, Frame, Hand, Leverage};
use crate::world::World;
use crate::world::coach::Role;
use crate::world::folk::bonds;
use crate::world::folk::persona::coaching;
use crate::world::folk::persona::negotiate;
use crate::world::folk::scene::{Kind as SceneKind, Said, Scene};

/// Who asked for the talk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// You called him in, called him or went to see him.
    You,
    /// He came to you, called you or called you in.
    Him,
}

/// Who leads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leads {
    /// You lead: he follows.
    You,
    /// He leads: you follow (a man below you only until he has said his
    /// piece).
    Him,
    /// You're close: neither of you runs it.
    Shared,
}

/// The power between you in this talk, from his side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Less,
    Even,
    More,
}

/// Who leads a talk, his part of it and the power between you.
#[derive(Clone, Debug, PartialEq)]
pub struct Lead {
    pub asked: Asked,
    pub leads: Leads,
    /// What is his to lead whoever leads the rest, in his own words.
    pub his_part: Vec<String>,
    pub power: Power,
    pub close: bool,
    /// He's your boss: above you whatever his hand, so his meeting is his
    /// to run even when he needs you more than you need him.
    pub above: bool,
    /// How the talk came about, from his side, when you asked for it ("He
    /// called this meeting"), and when he did ("You made this call").
    pub came: &'static str,
    pub yours: &'static str,
}

/// Trust in you, 0-1, at which a man who isn't your player is close
/// enough to share the lead. Proposed, not confirmed.
pub const CLOSE_TRUST: f32 = 0.75;

/// Your own business pushed past the lead of a man who leads and holds
/// more of the power, or is your boss: a quarter of a jab's trust (a doubt's 0.04,
/// `hits::base`), once a talk. Proposed, not confirmed.
pub const PAST_LEAD: f32 = -0.01;

/// The meetings about his job, his conduct, your goals or a rules matter:
/// closeness doesn't share their lead.
pub const FORMAL: [SceneKind; 7] = [
    SceneKind::Interview,
    SceneKind::Discipline,
    SceneKind::Firing,
    SceneKind::Holdover,
    SceneKind::CombineTalk,
    SceneKind::BossMeeting,
    SceneKind::Compliance,
];

/// Who asked for the talk, by the meeting. None for a room, the press, a
/// date and the scenes this lane doesn't read yet (Ground's week, a
/// network trip, your family's moments).
pub fn asked(w: &World, s: &Scene) -> Option<Asked> {
    use SceneKind as K;
    // He asked for it himself (`Scene::his_ask`), whatever the kind: the
    // player at your door, the recruit or the agent who rang you.
    if s.his_ask {
        return Some(Asked::Him);
    }
    Some(match s.kind {
        // You called him in, called him or went to see him.
        K::Holdover
        | K::StaffReport
        | K::Recruiting
        | K::Academic
        | K::Trainer
        | K::Plan
        | K::OldCoach
        | K::Interview
        | K::Firing
        | K::Discipline
        | K::StaffMeeting
        | K::CombineTalk
        | K::DraftTalk
        | K::Sitdown
        | K::Reference
        | K::HomeVisit
        | K::PortalCall
        | K::PortalVisit
        | K::RecruitCall
        | K::RecruitMessage
        | K::OfficialTalk
        | K::Capital => Asked::You,
        // A one-on-one he asked for, to tell you he means to leave.
        K::OneOnOne => {
            if he_asked(w, s) {
                Asked::Him
            } else {
                Asked::You
            }
        }
        // An agent calling back on your offer.
        K::Negotiation if s.b == negotiate::BACK => Asked::Him,
        K::Negotiation => Asked::You,
        // He came to you, called you or called you in.
        K::BossFirst
        | K::BossMeeting
        | K::Gm
        | K::Tour
        | K::Booster
        | K::StaffLine
        | K::Proposal
        | K::StarPower
        | K::SecondOpinion
        | K::Ritual
        | K::ParentCall
        | K::FamilyCall
        | K::SigneeRelease
        | K::CollegeCall
        | K::JobInterview
        | K::JobCall
        | K::ReachOut
        | K::Backchannel
        // A rules matter (infractions lane IF6): your director of
        // compliance brings it to you, the NCAA's investigator interviews
        // you, your athletic director gives you the decision.
        | K::Compliance => Asked::Him,
        _ => return None,
    })
}

/// A one-on-one he asked for without the meeting saying so: he means to
/// enter the portal and came to tell you, as the meeting opened
/// (`talks::one_on_one_open`). A man whose college career ends this year
/// has no portal to tell you about. A meeting filed for his ask says so
/// itself (`Scene::his_ask`).
fn he_asked(w: &World, s: &Scene) -> bool {
    let id = s.a as u32;
    let Some(i) = crate::world::folk::person(w, id) else { return false };
    crate::world::folk::talks::asked_to_leave(w, id) && !super::standing::road(w, i).college_ends()
}

/// Who leads the talk with him, his part and the power between you. None
/// for a room or a meeting this lane doesn't read.
pub fn read(w: &World, s: &Scene, room: &Room, him: Them) -> Option<Lead> {
    if matches!(room.channel, Channel::Group(_)) {
        return None;
    }
    let asked = asked(w, s)?;
    let lev = leverage::read(w, Some(s), him);
    let close = close(w, him) && !FORMAL.contains(&s.kind);
    let leads = match (close, asked) {
        (true, _) => Leads::Shared,
        (false, Asked::You) => Leads::You,
        (false, Asked::Him) => Leads::Him,
    };
    let mut his_part = Vec::new();
    if let Some(l) = lev.as_ref().filter(|l| strong_stake(l)) {
        his_part.push(format!(
            "Yours to lead whoever leads the rest: {}. Your hand is strong there, so when the talk comes to it you set the terms and let him come to you",
            l.stake
        ));
    }
    if room.channel == Channel::InPerson(Place::Home) {
        his_part.push("It's your home: the welcome is yours, and so is your family, whom you speak for".into());
    }
    let power = power(w, him, lev.as_ref());
    let came = match room.channel {
        _ if crate::world::folk::talks::is_check_in(s) => "He stopped to talk with you where you are",
        _ if matches!(s.kind, SceneKind::Interview | SceneKind::CombineTalk) => "He's interviewing you",
        Channel::InPerson(Place::Home) => "He came to see you at home",
        Channel::InPerson(Place::Office) => "He called this meeting",
        Channel::InPerson(_) => "He came to talk with you",
        Channel::Phone | Channel::Video => "He called you",
        Channel::Letter => "He wrote to you",
        _ => "He reached out to you",
    };
    let yours = match room.channel {
        _ if s.kind == SceneKind::JobInterview => "You're interviewing him",
        _ if s.kind == SceneKind::Compliance && s.b == crate::world::infractions::yours::INTERVIEW => {
            "You're interviewing him"
        }
        Channel::Phone | Channel::Video => "You made this call",
        Channel::InPerson(_) => "You asked for this meeting",
        _ => "You reached out to him",
    };
    let above = makeup::kind(w, him) == Kind::Boss;
    Some(Lead { asked, leads, his_part, power, close, above, came, yours })
}

/// A stake he decides, alone or with you, holding the stronger hand.
fn strong_stake(l: &Leverage) -> bool {
    l.hand == Hand::Strong && matches!(l.decides, Decides::Him | Decides::Both)
}

/// Whether he is close to you: a player you coach by his bond with you
/// ("trusts you" or more), anyone else by his trust in you.
pub fn close(w: &World, him: Them) -> bool {
    match (him, makeup::kind(w, him)) {
        (Them::Player(id), Kind::Player) => bonds::tells_you(w, id),
        _ => super::trust_of(w, him) >= CLOSE_TRUST,
    }
}

/// You're the head coach: the men on your staff work for you.
pub fn head_coach(w: &World) -> bool {
    makeup::your_coach(w).and_then(|c| w.coaches.get(c)).and_then(|c| c.job).is_none_or(|j| j.role == Role::HeadCoach)
}

/// The power between you, from his side: a man below you has less unless
/// his hand is strong, your boss more unless his hand is weak, anyone else
/// by his hand (and even with no read).
pub fn power(w: &World, him: Them, lev: Option<&Leverage>) -> Power {
    let hand = lev.map(|l| l.hand);
    let below = |h: Option<Hand>| if h == Some(Hand::Strong) { Power::Even } else { Power::Less };
    let by_hand = |h: Option<Hand>| match h {
        Some(Hand::Weak) => Power::Less,
        Some(Hand::Strong) => Power::More,
        _ => Power::Even,
    };
    // The rules decide it, not him (an official, compliance): even.
    if lev.is_some_and(|l| l.frame == Frame::Rules) {
        return Power::Even;
    }
    match makeup::kind(w, him) {
        Kind::Boss => {
            if hand == Some(Hand::Weak) {
                Power::Even
            } else {
                Power::More
            }
        }
        Kind::Player | Kind::Recruit | Kind::Transfer | Kind::Prospect => below(hand),
        // Your staff work for you when you're the head coach; beside you
        // when you're an assistant, they're your colleagues.
        Kind::Staff if head_coach(w) => below(hand),
        Kind::Staff => Power::Even,
        // A candidate for a job on your staff.
        Kind::OtherCoach | Kind::HsCoach if matches!(him, Them::Coach(c) if coaching::interviewing(w, c)) => {
            below(hand)
        }
        Kind::Partner => Power::Even,
        _ => by_hand(hand),
    }
}

impl Lead {
    /// He leads and is the stronger man, by the power between you or as
    /// your boss: your own business before he's done with his pushes past
    /// his lead.
    pub fn over_you(&self) -> bool {
        self.leads == Leads::Him && (self.power == Power::More || self.above)
    }

    /// The lead in words for his card, in the second person; the coach is
    /// "he" (the card's own pronouns turn it).
    pub fn card(&self) -> Vec<String> {
        let (came, yours) = (self.came, self.yours);
        let mut out = vec![match (self.leads, self.power) {
            (Leads::Shared, _) => {
                "You two are close, so neither of you runs this talk: it goes where you both take it, and you bring up your own business when it fits".to_string()
            }
            (Leads::You, _) => format!(
                "{came}, so this talk is his to lead: he opens it and sets what you talk about. Follow his lead: answer what he raises, and bring up your own business when he gives you room or once he's done with his"
            ),
            (Leads::Him, Power::More) => {
                format!("{yours}, so it's yours to lead: you set what you talk about, and he follows you")
            }
            (Leads::Him, Power::Even) => format!(
                "{yours}, so you open it: say what you came to say. After that, you talk it through as equals"
            ),
            (Leads::Him, Power::Less) => format!(
                "{yours}, so you open it: say what you came to say. Once you've said your piece, he takes it from there: follow his lead"
            ),
        }];
        out.extend(self.his_part.iter().cloned());
        out.push(
            match self.power {
                Power::Less => {
                    "He holds more of the power here than you do. You follow where he takes the talk and wait your turn; when you want something, you ask rather than tell, and you soften a push. That's your place, not meekness: your ambition and your edge still come through in what you say"
                }
                Power::Even => "You meet as equals here: you hold your own and give him his due",
                Power::More => {
                    "You hold more of the power here: you hold your ground and let him come to you, without ever talking down to him"
                }
            }
            .to_string(),
        );
        out
    }
}

/// Your line put your own business on the table: something you ask of him,
/// a decision of yours, a threat or a deadline, or you took the talk where
/// you want it (talk direction lane TD3, item 1: "let's talk about
/// recruiting", "we'll get to that later" in his meeting).
pub fn pushes(reading: &Reading) -> bool {
    !reading.steer.is_empty()
        || reading
            .acts
            .iter()
            .any(|a| matches!(a, Act::Request(_) | Act::Decision(_) | Act::Threat { .. } | Act::Deadline(_)))
}

/// He gave you the floor: his last line asked you something.
pub fn gave_room(s: &Scene) -> bool {
    s.lines.iter().rev().find(|l| l.by > 1).is_some_and(|l| l.text.trim_end().ends_with('?'))
}

/// His first words, held while you led the talk in (`Scene::held`), for
/// his card: he says them on his first answer.
pub fn held_words(held: &[Said]) -> Vec<String> {
    held.iter()
        .filter(|l| l.by > 1)
        .map(|l| {
            format!(
                "what you came in ready to say, now that he has opened the talk (after you answer him): \"{}\"",
                crate::world::folk::plain(&l.text)
            )
        })
        .collect()
}

/// His own business, held while you led the talk (`scene::hold_own`), for
/// his card once its moment comes: he raises it now, in his own words,
/// after he answers you.
pub fn own_words(held: &[Said]) -> Vec<String> {
    held.iter()
        .filter(|l| l.by > 1)
        .map(|l| {
            format!(
                "what was on your mind when he called, now that there's room for it (after you answer him, in your own words): \"{}\"",
                crate::world::folk::plain(&l.text)
            )
        })
        .collect()
}
