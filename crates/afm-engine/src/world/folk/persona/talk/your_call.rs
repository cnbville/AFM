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
//! Which meetings and answers are listed is Claude's call, proposed, not
//! confirmed.

use crate::world::folk::captain::taken;
use crate::world::folk::scene::{Kind, Pick, Scene};

/// The ear's action that gives one of the meeting's own answers (its value
/// the answer's tag on the card).
pub const CALL: &str = "meeting_call";

/// Each meeting's own answers that no other word of the ear reaches. Picks
/// that only file the meeting ("Noted.") are left out: ending the talk does
/// the same. The codes repeat across kinds, so a code alone is never enough.
const CALLS: [(Kind, &[u32]); 14] = [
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
    // A hurt man who wants another doctor: your own doctors make the call.
    (Kind::SecondOpinion, &[701]),
    // The veterans' rookie rituals.
    (Kind::Ritual, &[600, 601, 602]),
    // A captain who broke a rule: his captaincy for a game or the season,
    // that alone, or leave it to him.
    (Kind::Discipline, &[taken::GAME, taken::SEASON, taken::ALONE, taken::LEAVE]),
    // The captains ask for a man who lost it.
    (Kind::Captains, &[taken::BACK, taken::NOT_YET, taken::NOT_THIS_SEASON]),
];

/// The meeting's own answers your line can give now, in the meeting's order:
/// only ones it still offers.
pub fn listed(s: &Scene) -> Vec<&Pick> {
    let codes = CALLS.iter().find(|x| x.0 == s.kind).map_or(&[][..], |x| x.1);
    s.picks.iter().filter(|p| !s.done && codes.contains(&p.code)).collect()
}

/// The answer the ear named: by its tag on the card (a1, a2...), or by its
/// own words when the ear gave those (`said`: the act's words).
pub fn named<'a>(s: &'a Scene, value: &str, said: &str) -> Option<&'a Pick> {
    let on = listed(s);
    let tag = value.trim().trim_start_matches(['a', 'A']);
    if let Ok(n) = tag.parse::<usize>() {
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
    crate::world::folk::plain(&p.label).trim_matches(['"', '.', ' ']).to_string()
}
