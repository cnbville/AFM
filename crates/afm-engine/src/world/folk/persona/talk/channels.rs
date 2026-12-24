//! Channels and who's in the room (sections 5.5 and 5.6): what each way of
//! talking allows, how long a line takes on it, who answers, and who can
//! be brought in. The NCAA's contact rules stay `calendar/contact.rs`'s
//! (a recruit's calls and messages, applied by the recruiting lane).
//!
//! Sizes are proposed, not confirmed, except where a built rule sets them:
//! a message is one exchange (`calendar/contact.rs`, the built messages).
//! A call runs about half a sit-down (5.5's table, as a video call does).
//! The built call's three exchanges (Cain 2026-11-12) are the points it can
//! make on a recruit's case, where asking him and the rest are free
//! (`case::CALL_EXCHANGES`, `pitch::exchanges_left`): never three lines.

use super::super::Them;
use super::super::ear::{Act, ActKind, Reading, Show};
use super::super::knows::Topic;
use super::super::room::{Channel, Place, Present, Room, Seat};
use super::super::terms::Decision;
use super::super::wants::Boil;
use super::MAX_LINES;
use crate::world::World;
use crate::world::folk::dialogue::TYPED_CHARS_A_MINUTE;
use crate::world::folk::scene::{Kind as SceneKind, Scene};
use crate::world::folk::{self as folk, Team};

/// What a channel allows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Allows {
    /// Film and numbers can be shown.
    pub film: bool,
    /// Someone can be brought in or asked to leave.
    pub bring_in: bool,
    /// The most lines before it ends.
    pub lines: u8,
    /// How long your words take, against a sit-down.
    pub pace: f32,
    /// You hear his answer through someone else, with their shade.
    pub secondhand: bool,
}

/// What a channel allows (5.5's table).
pub fn allows(c: Channel) -> Allows {
    let a = |film, bring_in, lines, pace, secondhand| Allows { film, bring_in, lines, pace, secondhand };
    match c {
        Channel::InPerson(_) => a(true, true, MAX_LINES, 1.0, false),
        // A call: about half a sit-down (5.5), as a video call. Until
        // 2026-12-11 it was three lines, the built call's three exchanges
        // read as lines: a hello, a question and a visit invite used them
        // all, and a recruit hung up on the third line with no point made
        // (the real-model replays). The exchanges stay the case's.
        Channel::Phone => a(false, false, MAX_LINES / 2, 1.0, false),
        // A text: one exchange, short and quick.
        Channel::Text => a(false, false, 1, 0.4, false),
        Channel::Video => a(true, false, MAX_LINES / 2, 1.0, false),
        // A call with whoever called for him (his family's call): a call.
        Channel::Through(_) => a(false, false, MAX_LINES / 2, 1.0, true),
        Channel::Letter => a(false, false, 1, 1.5, false),
        Channel::Group(_) => a(true, true, MAX_LINES / 2, 1.0, false),
    }
}

/// Minutes your words take on a channel (`dialogue::TYPED_CHARS_A_MINUTE`,
/// the built pace of a typed line).
pub fn minutes(c: Channel, words: &str) -> f32 {
    words.chars().count() as f32 / f32::from(TYPED_CHARS_A_MINUTE) * allows(c).pace
}

/// Who else hears it, 0 alone to 1 a room (`TellParts.room`).
pub fn crowd(room: &Room) -> f64 {
    let others = room.present.len().saturating_sub(1) as f64;
    match room.channel {
        Channel::Group(_) => 1.0,
        _ => (others / 3.0).min(1.0),
    }
}

/// Who answers this line, when it isn't the man across (5.6): with his
/// agent in the room the agent talks money and terms; his high school
/// coach answers the questions on his grades, his character and the
/// schools; a family that does the talking answers all but the kid's own
/// football; through someone else, that person answers.
pub fn speaker(room: &Room, reading: &Reading) -> Option<(Them, Seat)> {
    if let Channel::Through(x) = room.channel {
        return Some((x, room.present.iter().find(|p| p.who == x).map_or(Seat::Family, |p| p.seat)));
    }
    let deal = reading.acts.iter().any(|a| matches!(a.kind(), ActKind::Offer | ActKind::Answer | ActKind::Deadline));
    let school = reading.acts.iter().any(|a| {
        matches!(a, Act::Question { topic: Topic::Grades | Topic::Character | Topic::Pitches, about: None, .. })
    });
    // His decider is in the room only when the family decides, and then
    // the family does the talking ("His parents do the talking"): they
    // answer every line but one whose questions are all put to him on his
    // own football, his health, his effort or how he feels. The kid
    // answered every question his parents were there to answer, then "how's
    // his year going?" in the first person, and "he'll get every chance to
    // compete" with "that doesn't matter much to me" (the talks audit,
    // 2026-11-16).
    let to_him = |a: &Act| {
        matches!(
            a,
            Act::Question { topic: Topic::Football | Topic::Injury | Topic::Effort | Topic::Mood, about: None, .. }
        )
    };
    let his_own = reading.acts.iter().any(to_him)
        && !reading.acts.iter().any(|a| matches!(a, Act::Question { .. }) && !to_him(a));
    let family = !his_own;
    room.present
        .iter()
        .filter(|p| p.speaks)
        .find(|p| {
            (p.seat == Seat::Agent && deal)
                || (p.seat == Seat::HsCoach && school)
                // A recruit's decider answers the money and the deal, and
                // what other schools have told the family (lane N5a).
                || (p.seat == Seat::Decider && (deal || school || family))
        })
        .map(|p| (p.who, p.seat))
}

/// The room for a one-on-one: him, across from you, in your office (or
/// wherever the scene says).
pub fn one_on_one(s: &Scene) -> Room {
    let place = place_of(&s.place);
    // A check-in on a moment that came by text is a call (mentoring day
    // lane CD2).
    let call = folk::talks::is_check_in(s) && s.place.starts_with("On the phone");
    Room {
        channel: if call { Channel::Phone } else { Channel::InPerson(place) },
        present: vec![Present { who: Them::Player(s.a as u32), seat: Seat::Across, speaks: false }],
    }
}

/// The room a scene's talk starts in: its facet's (a recruit's talk, a
/// college staff's call: lane N5a), else a one-on-one.
pub fn room_for(w: &World, s: &Scene) -> Room {
    super::recruit::room(w, s)
        .or_else(|| super::hs_call::room(s))
        .or_else(|| super::super::meetings::room(w, s))
        .unwrap_or_else(|| one_on_one(s))
}

/// The room a scene's talk is held in, whatever its kind: the open talk's
/// (with whoever you brought in), else the one its lane sets (someone in
/// your building, lane N5c; a negotiation's call, lane N5b; the older
/// meetings; a group's room, lane N5d; a recruit's talk or a college
/// staff's call, lane N5a), else a one-on-one's. None for a scene that is
/// no talk with anyone (a press conference, a story meeting, a briefing
/// with nobody across).
pub fn room_of(w: &World, s: &Scene) -> Option<Room> {
    use super::super::{gameday::group, meetings, negotiate, office};
    super::store::room(w, s.id)
        .or_else(|| office::plays(s.kind).then(|| office::room(w, s)).flatten())
        .or_else(|| negotiate::room(w, s))
        .or_else(|| meetings::room(w, s))
        .or_else(|| group::room(w, s))
        .or_else(|| super::recruit::room(w, s))
        .or_else(|| super::hs_call::room(s))
        .or_else(|| (s.kind == SceneKind::OneOnOne).then(|| one_on_one(s)))
}

/// Who a scene's talk is with: everyone in its room but you. Empty for a
/// room of people (the team, a position room, the council, your staff, the
/// parents, a camp's coaches: lane N5d's groups), which is no one man's
/// talk, and for a scene with nobody across.
pub fn parties(w: &World, s: &Scene) -> Vec<Them> {
    if super::super::gameday::group::is_group(s) {
        return Vec::new();
    }
    let Some(room) = room_of(w, s) else { return Vec::new() };
    if matches!(room.channel, Channel::Group(_)) {
        return Vec::new();
    }
    let me = super::super::makeup::your_coach(w).map(Them::Coach);
    let mut v: Vec<Them> = Vec::new();
    let through = match room.channel {
        Channel::Through(x) => Some(x),
        _ => None,
    };
    for who in room.present.iter().map(|p| p.who).chain(through) {
        if Some(who) != me && !v.contains(&who) {
            v.push(who);
        }
    }
    v
}

/// A place from a scene's words.
fn place_of(words: &str) -> Place {
    let w = words.to_lowercase();
    if w.contains("locker") {
        Place::LockerRoom
    } else if w.contains("field") || w.contains("practice") {
        Place::Field
    } else if w.contains("sideline") {
        Place::Sideline
    } else if w.contains("home") || w.contains("living room") {
        Place::Home
    } else {
        Place::Office
    }
}

/// Whether someone can be brought into the room: someone on your staff or
/// your roster (a former player's story comes with the recruiting lane).
pub fn can_bring(w: &World, who: Them) -> bool {
    let Some(team) = Team::seat(w) else { return false };
    match who {
        Them::Player(id) => folk::person(w, id).is_some_and(|i| team.roster(w).contains(&i)),
        Them::Coach(c) => w.coaches.get(c).and_then(|c| c.job).is_some_and(|j| Team::from_employer(j.employer) == team),
        _ => false,
    }
}

/// The seat someone you bring takes.
pub fn brought_seat(who: Them) -> Seat {
    match who {
        Them::Coach(_) => Seat::YourStaff,
        _ => Seat::Listener,
    }
}

/// Whether a thing can be shown on a channel: only real things, and film
/// and numbers need a screen.
pub fn can_show(c: Channel, sh: Show) -> bool {
    match sh {
        Show::Facility => {
            matches!(c, Channel::InPerson(Place::Facility | Place::Office | Place::LockerRoom | Place::Field))
        }
        Show::Film | Show::Numbers | Show::Alumni => allows(c).film,
    }
}

/// A person's name for a line.
pub fn name(w: &World, who: Them) -> String {
    match who {
        Them::Player(id) => folk::person(w, id).map_or_else(|| "He".into(), |i| w.people[i].name.clone()),
        Them::Coach(c) => w.coaches.get(c).map_or_else(|| "The coach".into(), |c| c.name.clone()),
        Them::Kin(id, k) => folk::person(w, id).map_or_else(
            || "His family".into(),
            |i| {
                let first = w.people[i].name.split_whitespace().next().unwrap_or("His").to_string();
                format!("{first}'s {}", kin_word(w, i, k))
            },
        ),
        Them::Drawn(super::super::wants::Kind::OtherCoach, prog) if (prog as usize) < w.programs.len() => {
            format!("{}'s recruiting coordinator", w.program_name(prog as usize))
        }
        _ => super::super::office::sit::name(w, who)
            .or_else(|| super::super::meetings::name(w, who))
            .or_else(|| super::super::assistant::of(w, who).map(|a| a.name.clone()))
            .unwrap_or_else(|| "He".into()),
    }
}

/// Who a member of his family is to him, the way the family is made up
/// (the parent's call's own words, `talks::parent_word`): the kid said "my
/// parent's the one who keeps me on track" (the talks audit, 2026-11-16).
/// One read with their pronouns (`pronoun::family`).
fn kin_word(w: &World, i: usize, k: u8) -> &'static str {
    crate::world::pronoun::family(w, i, k).0
}

/// Who he is to a member of his family, in their words (talk arguments
/// lane WA2): "your son", "your grandson", the young man a handler trains
/// or a guardian took in. Read off the same family read as `kin_word`, so
/// the card's "your grandson" and the talk's "his grandmother" agree.
pub fn son_word(w: &World, i: usize, k: u8) -> &'static str {
    match kin_word(w, i, k) {
        "handler" => "the young man you train",
        "grandmother" => "your grandson",
        "guardian" => "the young man in your care",
        _ => "your son",
    }
}

/// Whom a speaker answers for, in the speaker's own words (talk arguments
/// item 6, lane WA2): "Andreas Jones, your son, whom the coach is
/// recruiting" on his mother's card, "your client" on his agent's. None
/// when the speaker is the man himself, or speaks for nobody.
pub fn speaks_for(w: &World, speaker: Them, him: Them) -> Option<String> {
    use super::super::makeup;
    use super::super::wants::Kind;
    if speaker == him {
        return None;
    }
    let Them::Player(id) = him else { return None };
    let i = folk::person(w, id)?;
    let to = match speaker {
        Them::Kin(of, k) if of == id => son_word(w, i, k),
        Them::Agent(_) => "your client",
        // His high school coach in the room (5.6).
        Them::Coach(_) => "your player",
        _ => return None,
    };
    let what = match makeup::kind(w, him) {
        Kind::Recruit => ", whom the coach is recruiting",
        Kind::Transfer => ", whom the coach is recruiting out of the transfer portal",
        Kind::Player => ", who plays for the coach",
        Kind::Prospect => ", a prospect the coach's team is weighing for the draft",
        _ => "",
    };
    Some(format!("{}, {to}{what}", w.people[i].name))
}

/// A person as the object of a line ("it didn't move him"): her, him or
/// them, by the one pronoun read (`pronoun::of`).
pub fn object(w: &World, who: Them) -> &'static str {
    crate::world::pronoun::of(w, who).him()
}

/// A decision in words.
pub fn decision_words(d: Decision) -> &'static str {
    match d {
        Decision::Benched => "he's benched",
        Decision::Starting => "he starts",
        Decision::Suspended => "he's suspended",
        Decision::Cut => "he's cut",
        Decision::Traded => "he's traded",
        Decision::OfferPulled => "the offer is pulled",
        Decision::CoachLetGo => "his coach is let go",
        Decision::PositionMoved(_) => "he's moving positions",
        Decision::Redshirt => "he'll redshirt",
    }
}

/// A decision on the man across, as he hears it (the voice reacts to it):
/// before this the card said "You tell him: his coach is let go" to the
/// coach being let go (Cain 2026-11-16).
pub fn decision_to(d: Decision, him: Them) -> &'static str {
    match d {
        Decision::Benched => "you're benched",
        Decision::Starting => "you're starting",
        Decision::Suspended => "you're suspended",
        Decision::Cut => "you're cut from the team",
        Decision::Traded => "you're being traded",
        Decision::OfferPulled => "your offer is pulled",
        Decision::CoachLetGo if matches!(him, Them::Coach(_)) => "he's letting you go: you're fired",
        Decision::CoachLetGo => "your coach is let go",
        Decision::PositionMoved(_) => "you're moving to a new position",
        Decision::Redshirt => "you'll redshirt this season",
    }
}

/// A decision for the confirm card, naming the man it's on.
pub fn decision_named(d: Decision, name: &str) -> String {
    match d {
        Decision::Benched => format!("{name} is benched"),
        Decision::Starting => format!("{name} starts"),
        Decision::Suspended => format!("{name} is suspended"),
        Decision::Cut => format!("{name} is cut"),
        Decision::Traded => format!("{name} is traded"),
        Decision::OfferPulled => format!("the offer to {name} is pulled"),
        Decision::CoachLetGo => format!("{name} is let go"),
        Decision::PositionMoved(_) => format!("{name} moves to a new position"),
        Decision::Redshirt => format!("{name} redshirts this season"),
    }
}

/// What you show, in words.
pub fn show_words(sh: Show) -> &'static str {
    match sh {
        Show::Film => "the film",
        Show::Numbers => "the numbers",
        Show::Facility => "the facility",
        Show::Alumni => "the players you've sent on from his spot",
    }
}

/// What boiling over looks like, as the game decided it (the voice says it).
pub fn boil_words(b: Boil) -> &'static str {
    match b {
        Boil::Quiet => "He shuts down and goes quiet.",
        Boil::Loud => "He raises his voice.",
        Boil::WalksOut => "He gets up and walks out.",
    }
}
