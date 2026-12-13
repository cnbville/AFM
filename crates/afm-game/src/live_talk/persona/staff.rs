//! Your staff in a room meeting (group meetings GM5, item 10, Cain
//! 2026-12-10 "agree on all"): your position coach at the board backs your
//! line to his players in his own words, with a detail of his own from his
//! room's season, or cuts across it when what's between you is nasty
//! (`crowd::speaks`, `crowd::Backing`); a holdover still tied to the man you
//! replaced stays cool, and his face says it (`crowd::faces`). Asked by name,
//! any coach of yours in the room answers for himself. In front of his
//! players he never talks about his own job, contract, money or future: his
//! card keeps his room's season and his history with you, and nothing of
//! his own case.

use afm_engine::world::World;
use afm_engine::world::folk::claims;
use afm_engine::world::folk::persona::crowd::{self, Backing};
use afm_engine::world::folk::persona::ear::{Say, Turn};
use afm_engine::world::folk::persona::room::{Channel, Group, Room, Seat};
use afm_engine::world::folk::persona::talk::Parts;
use afm_engine::world::folk::persona::{Them, makeup, review};
use afm_engine::world::folk::scene::Scene;

use super::{EarKeys, VoiceCard, cards};

/// The most of his room's season his card carries. Proposed, not
/// confirmed.
pub const FACTS: usize = 3;

/// One of your coaches answering a line in a room (asked by name).
pub fn answering(room: &Room, t: &Turn) -> Option<usize> {
    let (who, seat) = t.speaker?;
    let Them::Coach(c) = who else { return None };
    (seat == Seat::YourStaff && crowd::plays(room)).then_some(c)
}

/// His room's season in a few true lines (the detail of his own he may
/// add): his season review's heaviest points (`review::review`), else his
/// unit's year (`claims::rooms::unit`).
pub fn room_facts(w: &World, c: usize) -> Vec<String> {
    let m = makeup::makeup(w, Them::Coach(c));
    let mut v: Vec<String> =
        review::review(w, c, &m).map(|r| r.points.into_iter().take(FACTS).collect()).unwrap_or_default();
    if v.is_empty()
        && let Some(x) = claims::rooms::unit(w, c).and_then(|u| u.year_words())
    {
        v.push(x);
    }
    v
}

/// Where he is in the room.
fn place(room: &Room) -> &'static str {
    match room.channel {
        Channel::Group(Group::Team) => {
            "You're on the head coach's staff, standing along the wall at the full team meeting with your players in the seats"
        }
        _ => "You coach this room, and you're at the board in its meeting while the head coach talks to your players",
    }
}

/// His card with what he'd never say in front of his players taken off:
/// his own job, standing, leverage, wants and life away from football. His
/// room's season goes on his football, true and known to him.
pub fn trim(w: &World, room: &Room, c: usize, vc: &mut VoiceCard) {
    vc.own_game.clear();
    vc.own_coaching.clear();
    vc.standing.clear();
    vc.leverage.clear();
    vc.life.clear();
    vc.told_coach.clear();
    vc.coach_told.clear();
    vc.coach_life.clear();
    vc.weighed.clear();
    vc.asks.clear();
    vc.asked_before.clear();
    vc.pressing = false;
    // The room's question on the table is a player's: his own asks never
    // come up in front of his players, so "you asked him" is never his (the
    // replay of 2026-12-11 told him the coach had answered his question).
    vc.heard.retain(|h| !h.starts_with("He answered the question you asked him"));
    // Standing in a room, he hasn't sat down alone with you yet.
    vc.known_you = vc
        .known_you
        .replace("This is your first talk alone with the coach", "You haven't sat down alone with the coach yet");
    vc.stakes = vec![
        place(room).into(),
        "Your players hear every word: never your own job, contract, money or future in front of them".into(),
    ];
    let facts = room_facts(w, c);
    if !facts.is_empty() {
        let mine = vc.football.trim().trim_end_matches('.').to_string();
        let lead = if mine.is_empty() { String::new() } else { format!("{mine}. ") };
        vc.football = format!("{lead}Your room this season (true, and you know all of it): {}", facts.join("; "));
    }
}

/// Your coach's line in his room (GM5): his card, his turn, and his words
/// said plainly if his voice fails. He speaks right after you, before the
/// room's man answers.
#[allow(clippy::too_many_arguments)]
pub fn speaking(
    w: &World,
    s: &Scene,
    room: &Room,
    parts: &Parts,
    t: &Turn,
    line: &str,
    keys: &EarKeys,
    c: usize,
    b: Backing,
) -> (VoiceCard, Turn, String) {
    let released: Vec<String> = match b {
        Backing::Backs => vec![
            "He backs the head coach in front of his players: the coach is right, said his own way, never by repeating the coach's words".into(),
            "He may add one detail of his own from his room this season, if one fits the coach's line: a man's name, a number, what the room will work on".into(),
            "One or two sentences, said to his players as much as to the coach".into(),
        ],
        Backing::Against => vec![
            "Things between him and the head coach have turned bad, and it shows in front of his players: he doesn't see this the coach's way and says so in a sentence, pointed but short, without cursing at the coach or making a scene".into(),
        ],
        Backing::Cool => Vec::new(),
    };
    let t2 = Turn {
        speaker: Some((Them::Coach(c), Seat::YourStaff)),
        crowd: Some(crowd::Turned { own: true, ..crowd::Turned::default() }),
        hits: t.hits.clone(),
        heat: t.heat,
        patience: t.patience,
        manner: t.manner.clone(),
        say: Say { released, ..Default::default() },
        ..Turn::default()
    };
    let mut vc = cards::voice(w, s, room, parts, &t2, line, keys);
    trim(w, room, c, &mut vc);
    // His turn reads nothing of his own: no stance, tell or lie of his.
    vc.stance.clear();
    vc.tell.clear();
    vc.lie.clear();
    vc.holding_back = false;
    vc.landed.clear();
    vc.felt.clear();
    (vc, t2, crowd::staff_words(w, c, b))
}
