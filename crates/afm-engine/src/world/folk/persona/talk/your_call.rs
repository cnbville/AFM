//! Answering a staff idea in your own words (2026-12-30). A trainer asks to
//! rest a man, a coordinator argues for more pressure, your recruiting
//! coordinator asks who calls the commits. Each of these meetings holds its
//! own answers as picks. Before this, a typed "Yes, rest him" could only
//! run what the ear's lists of asks, decisions and actions name, and the
//! meeting's own answers were on none of them: he said "You got it, Coach"
//! and the man still played.
//!
//! Now the ear's card lists the answers the meeting waits on (`listed`),
//! your line names one of them (`CALL`), and once you confirm it the
//! meeting lands it as its pick (`wrap::own_answer`, `wrap::decide`): the
//! same rules, the same outcome as the button. An answer a line already
//! reaches by another word (a coach let go, a second opinion, a player who
//! starts) stays with that word and lands the same way, and a line that
//! says both brings one card (`wrap::own_answer` tells them apart).
//!
//! A player, a recruit, his family or a caller waits on an answer the same
//! way (2026-12-31, the same cause): a star who wants the ball, a signee who
//! asks out of his signing, a broken rule or an arrest, a captain's place,
//! an announcement call, an offer to a family on campus, a call about a player, where a relationship is
//! going. In those meetings every pick is an answer (`every`), so a new
//! ruling or a new name on the captain's list is on the card with no row
//! here. A parent's call and the parents' meeting aren't: their picks are
//! things you say, and a typed line already counts as said.
//!
//! A broken rule and an NCAA, association, league or Commission case wait
//! on you the same way (2026-12-31, the same cause): report it, cooperate,
//! tell the truth, agree or contest. Those answers can't be taken back and
//! some of them break a rule of their own (`grave`), so in those meetings
//! (`careful`) the ear also names every answer the line could mean and
//! whether it was said outright, and a line that leaves it open decides
//! nothing: the person across asks you straight which you mean
//! (`careful_answer`). With them came the last meetings that waited on you
//! unheard: a booster in the locker room, a booster's want, the name on the
//! building, your boss's goals for the class, the week at the map, a man
//! back from the road, the clinic, the old coach.
//!
//! Which meetings and answers are listed is Claude's call, proposed, not
//! confirmed.

use crate::world::folk::scene::{Kind, Pick, Scene};
use crate::world::folk::{backers, owner_press};

/// The ear's action that gives one of the meeting's own answers (its value
/// the answer's tag on the card).
pub const CALL: &str = "meeting_call";

/// Each meeting's own answers that no other word of the ear reaches. Picks
/// that only file the meeting ("Noted.") are left out: ending the talk does
/// the same. The codes repeat across kinds, so a code alone is never enough.
const CALLS: [(Kind, &[u32]); 16] = [
    // A young starter (do it, a rotation, no), a man to rest (rest him, he
    // plays), who plays in the last game (rest them, a series or two, play
    // to win).
    (Kind::Proposal, &[75, 76, 77, 78, 79, 80, 81, 82]),
    // A coordinator's case after a game: do it, halfway, no. A change of
    // your own instead is the plan ask.
    (Kind::StaffMeeting, &[951, 952, 953]),
    // A man who is slipping: send him to you, or his coach stays on him.
    (Kind::StaffLine, &[400, 401]),
    // Your arrival: the roster read, the commits, the men who may leave,
    // the hurt, the grades, the staff you inherit.
    (Kind::Plan, &[40, 41]),
    (Kind::Recruiting, &[90, 91]),
    (Kind::FlightRisks, &[81, 82]),
    (Kind::Trainer, &[70, 71]),
    (Kind::Academic, &[60]),
    (Kind::Holdover, &[20, 21, 30, 31, 32, 33, 34]),
    // The staff's calls on the roster: tell the men it is moving on from,
    // trim to the limit.
    (Kind::StaffReport, &[42, 44]),
    // The veterans' rookie rituals.
    (Kind::Ritual, &[600, 601, 602]),
    // A date: call it off tonight, or end it. The rest is how the night goes.
    (Kind::Date, &[864, 865]),
    // What a booster wants: you give your word, or you tell him no. Thanks
    // and small talk are only talk.
    (Kind::Booster, &[100, 101]),
    // The name on the new building: you back the booster's, or you leave it.
    (Kind::BossMeeting, &[backers::NAMING, backers::NAMING + 1]),
    // The coach before you: he helps with the program.
    (Kind::OldCoach, &[160]),
    // The youth coaches: you run a clinic for them.
    (Kind::Feeder, &[150]),
];

/// Your boss's goals for the class: take it, argue it down, make it bigger,
/// hold you to another. "Why that one?" is a question.
const GOALS: [u32; 4] = [60, 61, 62, 63];

/// The meetings where every pick is an answer someone waits on from you: a
/// star's ask, a signee who wants out, a ruling on a broken rule or an
/// arrest, a captain's place, a hurt man who wants another doctor, a call
/// about a player or a favour, a recruit telling you where he's going, and
/// someone you met or are seeing who waits on a yes or a no.
fn every(s: &Scene) -> bool {
    use crate::world::folk::dating;
    use crate::world::ground::scenes;
    match s.kind {
        Kind::StarPower
        | Kind::SigneeRelease
        | Kind::Discipline
        | Kind::Captains
        | Kind::SecondOpinion
        | Kind::Backchannel
        | Kind::ReachOut => true,
        Kind::Compliance => true,
        // A booster in the locker room: pull his pass, draw a line, let it go.
        Kind::Booster => backers::is_pass_test(s),
        Kind::Ground => matches!(scenes::kind_of(s), Some(scenes::Kind::Announcement | scenes::Kind::Meeting)),
        Kind::Date => matches!(s.b, dating::MEET | dating::ASKS),
        _ => false,
    }
}

/// An answer that fits some of a kind's meetings, where the code alone
/// would name another thing in the rest: your boss's goals for the class,
/// and on Ground a man sent back out, a tape, a coach asked to your clinic.
fn here(s: &Scene, p: &Pick) -> bool {
    use crate::world::ground::scenes::Kind as Ground;
    match s.kind {
        // Your owner wants a coordinator gone: the change, time, or no.
        Kind::BossMeeting if owner_press::ours(s) => owner_press::answers(p.code),
        Kind::BossMeeting => s.c == crate::world::ground::campaign::talk::CODE && GOALS.contains(&p.code),
        Kind::Ground => match crate::world::ground::scenes::kind_of(s) {
            Some(Ground::NightCalls) => matches!(p.mv.as_str(), "Send") || p.label == "Get me his tape",
            Some(Ground::CoachCall | Ground::SchoolVisit) => p.mv == "Invite",
            _ => false,
        },
        _ => false,
    }
}

/// A meeting whose answers can't be taken back: a broken rule or a case,
/// and an owner who wants your coordinator gone (`owner_press`). There a line that could mean more than one of them decides nothing.
/// Proposed, not confirmed.
pub fn careful(s: &Scene) -> bool {
    s.kind == Kind::Compliance || owner_press::ours(s)
}

/// An answer that breaks a rule of its own or hides one: handled inside,
/// sat on, the story put straight, a lie, a refusal, a deal paid another
/// way. The ear's card marks it (`actions::call_lines`), so a soft way of
/// putting it is never taken for the thing itself.
pub fn grave(s: &Scene, p: &Pick) -> bool {
    const GRAVE: [u32; 11] = [603, 604, 612, 622, 623, 703, 704, 713, 812, 912, 943];
    careful(s) && GRAVE.contains(&p.code)
}

/// What a line comes to in a `careful` meeting.
#[derive(Clone, Debug)]
pub enum Careful<'a> {
    /// It gives this answer and no other.
    Given(&'a Pick),
    /// It leaves the matter open between these, or only hints at one.
    Unclear(Vec<&'a Pick>),
}

/// Reads the ear's answer in a careful meeting: one tag is the answer his
/// line gives, two or more all it could mean, a question mark after a tag
/// one he only hints at. None when the line gives no answer at all.
pub fn careful_answer<'a>(s: &'a Scene, given: &str) -> Option<Careful<'a>> {
    let listed = listed(s);
    let mut on: Vec<&Pick> = Vec::new();
    let lower = given.to_ascii_lowercase();
    for x in lower.split(|c: char| !c.is_ascii_alphanumeric()) {
        let at = x.strip_prefix('a').and_then(|n| n.parse::<usize>().ok()).and_then(|n| n.checked_sub(1));
        if let Some(&p) = at.and_then(|n| listed.get(n))
            && !on.iter().any(|y| y.code == p.code)
        {
            on.push(p);
        }
    }
    // The answer's own words with no tag.
    if on.is_empty() {
        on.extend(named(s, given, ""));
    }
    match on[..] {
        [] => None,
        [p] if !given.contains('?') => Some(Careful::Given(p)),
        _ => Some(Careful::Unclear(on)),
    }
}

/// The meeting's own answers your line can give now, in the meeting's order:
/// only ones it still offers.
pub fn listed(s: &Scene) -> Vec<&Pick> {
    let codes = CALLS.iter().find(|x| x.0 == s.kind).map_or(&[][..], |x| x.1);
    let all = every(s);
    s.picks.iter().filter(|p| !s.done && (all || codes.contains(&p.code) || on_the_spot(s, p) || here(s, p))).collect()
}

/// A scholarship offer on the spot to a family on your campus: the
/// ear's own word for an offer reaches nobody there, since the talk is with
/// the parents, so said in words it was talk only.
pub fn on_the_spot(s: &Scene, p: &Pick) -> bool {
    s.kind == Kind::Ground && p.mv == "Offer"
}

/// The answer the ear named: by its tag on the card (a1, a2...), or by its
/// own words when the ear gave those (`said`: the act's words). A tag with
/// its words (a2: "Rest him") goes by the tag.
pub fn named<'a>(s: &'a Scene, value: &str, said: &str) -> Option<&'a Pick> {
    let on = listed(s);
    let tag = value.trim().trim_start_matches(['a', 'A']);
    let digits = tag.chars().take_while(char::is_ascii_digit).count();
    let tagged = tag[digits..].trim_start().chars().next().is_none_or(|c| ":.)\"".contains(c));
    if let Some(n) = tag[..digits].parse::<usize>().ok().filter(|_| tagged) {
        return on.get(n.checked_sub(1)?).copied();
    }
    let plain = |x: &str| {
        let x: String = x.chars().map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { ' ' }).collect();
        format!(" {} ", x.split_whitespace().collect::<Vec<_>>().join(" "))
    };
    let (value, said) = (plain(value), plain(said));
    let mut hits = on.into_iter().filter(|p| {
        let own = plain(&words(p));
        value.contains(&own) || said.contains(&own)
    });
    hits.next().filter(|_| hits.next().is_none())
}

/// An answer's words as you'd say them, with no quotes or full stop.
pub fn words(p: &Pick) -> String {
    crate::world::folk::plain(&p.label).replace('"', "").trim_matches(['.', ' ']).to_string()
}
